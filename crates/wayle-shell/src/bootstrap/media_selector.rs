//! Smart MPRIS active player auto-selector.
//!
//! Works around upstream `wayle-media` limitations:
//! 1. `select_best_player` picks `players.first()` over paused players with track metadata.
//! 2. `PlaybackStatus` changes do not trigger active player re-selection.

use std::{collections::HashMap, sync::Arc};

use futures::StreamExt;
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};
use wayle_config::ConfigService;
use wayle_media::{
    MediaService,
    core::player::Player,
    types::{PlaybackState, PlayerId},
};

use crate::glob;

#[derive(Debug, Clone)]
pub(crate) struct PlayerCandidate {
    pub(crate) id: PlayerId,
    pub(crate) bus_name: String,
    pub(crate) state: PlaybackState,
    pub(crate) has_metadata: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SwitchReason {
    ListChanged,
    StateOrMetadataChanged,
}

pub(crate) fn has_meaningful_title(title: &str) -> bool {
    let trimmed = title.trim();
    !trimmed.is_empty() && trimmed != "Unknown"
}

fn candidate_tier(candidate: &PlayerCandidate) -> u8 {
    match (candidate.state, candidate.has_metadata) {
        (PlaybackState::Playing, _) => 3,
        (PlaybackState::Paused, true) => 2,
        (PlaybackState::Stopped, true) => 1,
        (PlaybackState::Paused, false) | (PlaybackState::Stopped, false) => 0,
    }
}

fn priority_rank(bus_name: &str, patterns: &[String]) -> usize {
    patterns
        .iter()
        .position(|pattern| glob::matches(pattern, bus_name))
        .unwrap_or(usize::MAX)
}

/// Returns the player ID to switch to, or `None` if the current selection should stay.
pub(crate) fn select_preferred_player(
    candidates: &[PlayerCandidate],
    priority_patterns: &[String],
    current_id: Option<&PlayerId>,
    reason: SwitchReason,
) -> Option<PlayerId> {
    if candidates.is_empty() {
        return None;
    }

    let best = candidates
        .iter()
        .enumerate()
        .min_by_key(|(idx, candidate)| {
            let tier = candidate_tier(candidate);
            let rank = priority_rank(&candidate.bus_name, priority_patterns);
            let is_current = current_id == Some(&candidate.id);
            (std::cmp::Reverse(tier), rank, !is_current, *idx)
        })
        .map(|(_, candidate)| candidate)?;

    let Some(current) = current_id.and_then(|id| candidates.iter().find(|c| &c.id == id)) else {
        return Some(best.id.clone());
    };

    if best.id == current.id {
        return None;
    }

    let best_tier = candidate_tier(best);
    let current_tier = candidate_tier(current);

    let should_switch = match reason {
        SwitchReason::ListChanged => best_tier > current_tier
            || (best_tier == current_tier
                && priority_rank(&best.bus_name, priority_patterns)
                    < priority_rank(&current.bus_name, priority_patterns)),
        SwitchReason::StateOrMetadataChanged => {
            (current.state != PlaybackState::Playing && best.state == PlaybackState::Playing)
                || (current_tier == 0 && best_tier >= 2)
        }
    };

    should_switch.then(|| best.id.clone())
}

fn build_candidates(players: &[Arc<Player>]) -> Vec<PlayerCandidate> {
    players
        .iter()
        .map(|player| PlayerCandidate {
            id: player.id.clone(),
            bus_name: player.id.bus_name().to_string(),
            state: player.playback_state.get(),
            has_metadata: has_meaningful_title(&player.metadata.title.get()),
        })
        .collect()
}

async fn evaluate_switch(
    media: &Arc<MediaService>,
    config: &Arc<ConfigService>,
    reason: SwitchReason,
) {
    let media_cfg = &config.config().modules.media;
    if !media_cfg.auto_switch_player.get() {
        return;
    }

    let players = media.player_list.get();
    let candidates = build_candidates(&players);
    let priority = media_cfg.player_priority.get();
    let current_id = media.active_player.get().map(|p| p.id.clone());

    if let Some(target_id) = select_preferred_player(&candidates, &priority, current_id.as_ref(), reason) {
        debug!(target = %target_id, ?reason, "auto-switching active media player");
        if let Err(err) = media.set_active_player(Some(target_id)).await {
            warn!(error = %err, "auto-switch active player failed");
        }
    }
}

/// Spawns a single global watcher that keeps `media.active_player` pointing at the most
/// relevant MPRIS player whenever players are added, change playback state, or gain metadata.
pub(super) fn spawn_media_auto_selector(media: Arc<MediaService>, config: Arc<ConfigService>) {
    tokio::spawn(async move {
        let mut player_tokens: HashMap<PlayerId, CancellationToken> = HashMap::new();
        let mut list_stream = Box::pin(media.player_list.watch());
        let mut auto_switch_stream = Box::pin(config.config().modules.media.auto_switch_player.watch());

        loop {
            tokio::select! {
                Some(players) = list_stream.next() => {
                    let current_ids: std::collections::HashSet<PlayerId> =
                        players.iter().map(|p| p.id.clone()).collect();

                    player_tokens.retain(|id, token| {
                        if current_ids.contains(id) {
                            true
                        } else {
                            token.cancel();
                            false
                        }
                    });

                    for player in &players {
                        if player_tokens.contains_key(&player.id) {
                            continue;
                        }
                        let token = CancellationToken::new();
                        player_tokens.insert(player.id.clone(), token.clone());
                        spawn_player_signal_watcher(
                            Arc::clone(&media),
                            Arc::clone(&config),
                            Arc::clone(player),
                            token,
                        );
                    }

                    evaluate_switch(&media, &config, SwitchReason::ListChanged).await;
                }
                Some(enabled) = auto_switch_stream.next() => {
                    if enabled {
                        evaluate_switch(&media, &config, SwitchReason::ListChanged).await;
                    }
                }
                else => break,
            }
        }

        for (_, token) in player_tokens {
            token.cancel();
        }
    });
}

fn spawn_player_signal_watcher(
    media: Arc<MediaService>,
    config: Arc<ConfigService>,
    player: Arc<Player>,
    token: CancellationToken,
) {
    tokio::spawn(async move {
        let mut state_stream = Box::pin(player.playback_state.watch());
        let mut title_stream = Box::pin(player.metadata.title.watch());

        // Skip initial replay emitted by Property::watch().
        let _ = state_stream.next().await;
        let _ = title_stream.next().await;

        loop {
            tokio::select! {
                () = token.cancelled() => break,
                Some(_) = state_stream.next() => {
                    evaluate_switch(&media, &config, SwitchReason::StateOrMetadataChanged).await;
                }
                Some(_) = title_stream.next() => {
                    evaluate_switch(&media, &config, SwitchReason::StateOrMetadataChanged).await;
                }
                else => break,
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(bus: &str, state: PlaybackState, has_metadata: bool) -> PlayerCandidate {
        PlayerCandidate {
            id: PlayerId::from_bus_name(bus),
            bus_name: bus.to_string(),
            state,
            has_metadata,
        }
    }

    #[test]
    fn prefers_paused_splayer_over_stopped_empty_browser() {
        let helium = candidate("org.mpris.MediaPlayer2.chromium.instance1", PlaybackState::Stopped, false);
        let splayer = candidate("org.mpris.MediaPlayer2.splayer_next.instance2", PlaybackState::Paused, true);
        let list = [helium.clone(), splayer.clone()];

        let selected = select_preferred_player(&list, &[], Some(&helium.id), SwitchReason::ListChanged);
        assert_eq!(selected, Some(splayer.id));
    }

    #[test]
    fn switches_when_other_player_starts_playing() {
        let helium = candidate("org.mpris.MediaPlayer2.chromium.instance1", PlaybackState::Stopped, false);
        let splayer = candidate("org.mpris.MediaPlayer2.splayer_next.instance2", PlaybackState::Playing, true);
        let list = [helium.clone(), splayer.clone()];

        let selected = select_preferred_player(
            &list,
            &[],
            Some(&helium.id),
            SwitchReason::StateOrMetadataChanged,
        );
        assert_eq!(selected, Some(splayer.id));
    }

    #[test]
    fn respects_manual_paused_selection_when_neither_plays() {
        let a = candidate("org.mpris.MediaPlayer2.alpha", PlaybackState::Paused, true);
        let b = candidate("org.mpris.MediaPlayer2.beta", PlaybackState::Paused, true);
        let list = [a.clone(), b.clone()];

        let selected = select_preferred_player(
            &list,
            &[],
            Some(&b.id),
            SwitchReason::StateOrMetadataChanged,
        );
        assert_eq!(selected, None);
    }

    #[test]
    fn priority_breaks_ties_among_playing_players() {
        let browser = candidate("org.mpris.MediaPlayer2.chromium", PlaybackState::Playing, true);
        let splayer = candidate("org.mpris.MediaPlayer2.splayer_next", PlaybackState::Playing, true);
        let list = [browser.clone(), splayer.clone()];
        let priority = vec![String::from("*splayer*")];

        let selected = select_preferred_player(
            &list,
            &priority,
            Some(&browser.id),
            SwitchReason::ListChanged,
        );
        assert_eq!(selected, Some(splayer.id));
    }

    #[test]
    fn ignores_unknown_placeholder_title() {
        assert!(!has_meaningful_title(""));
        assert!(!has_meaningful_title("   "));
        assert!(!has_meaningful_title("Unknown"));
        assert!(has_meaningful_title("Iced Tea"));
    }
}
