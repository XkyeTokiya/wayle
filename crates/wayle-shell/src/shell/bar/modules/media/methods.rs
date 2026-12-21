use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use relm4::{ComponentController, ComponentSender, gtk, gtk::prelude::*};
use wayle_config::schemas::modules::{MediaConfig, MediaVisibilityMode};
use wayle_media::{core::player::Player, types::PlaybackState};
use wayle_widgets::prelude::BarButtonInput;

use super::{MediaModule, helpers, messages::MediaCmd};
use crate::shell::bar::dropdowns::media::helpers as dd_helpers;

const BAR_ART_TEXTURE_PX: i32 = 64;

pub(crate) fn has_meaningful_title(title: &str) -> bool {
    let trimmed = title.trim();
    !trimmed.is_empty() && trimmed != "Unknown"
}

pub(crate) fn should_be_visible(
    mode: MediaVisibilityMode,
    has_player: bool,
    state: PlaybackState,
    title: &str,
) -> bool {
    match mode {
        MediaVisibilityMode::Always => true,
        MediaVisibilityMode::HideWhenNoPlayer => has_player,
        MediaVisibilityMode::HideWhenIdle => {
            has_player
                && (state == PlaybackState::Playing
                    || (state == PlaybackState::Paused && has_meaningful_title(title)))
        }
        MediaVisibilityMode::OnlyWhenPlaying => has_player && state == PlaybackState::Playing,
    }
}

pub(crate) fn progress_fraction(position: Duration, length: Option<Duration>) -> f64 {
    match length {
        Some(len) if !len.is_zero() => (position.as_secs_f64() / len.as_secs_f64()).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

impl MediaModule {
    pub(super) fn is_rich_mode(&self) -> bool {
        self.show_cover_art || self.show_controls || self.show_progress
    }

    pub(super) fn play_pause_icon(&self) -> &'static str {
        match self.playback_state {
            PlaybackState::Playing => "ld-pause-symbolic",
            PlaybackState::Paused | PlaybackState::Stopped => "ld-play-symbolic",
        }
    }

    pub(super) fn display_label_max_chars(&self) -> i32 {
        if self.label_max_length == 0 {
            -1
        } else {
            self.label_max_length.min(i32::MAX as u32) as i32
        }
    }

    pub(super) fn update_disc_mode(root: &gtk::Box, enabled: bool) {
        if enabled {
            root.add_css_class("media-disc");
        } else {
            root.remove_css_class("media-disc");
        }
    }

    pub(super) fn update_spinning_state(root: &gtk::Box, state: PlaybackState) {
        match state {
            PlaybackState::Playing => {
                root.add_css_class("media-spinning");
            }
            PlaybackState::Paused | PlaybackState::Stopped => {
                root.remove_css_class("media-spinning");
            }
        }
    }

    pub(super) fn sync_display_config(&mut self, media_config: &MediaConfig) {
        self.show_cover_art = media_config.show_cover_art.get();
        self.show_controls = media_config.show_controls.get();
        self.show_progress = media_config.show_progress.get();
        self.show_icon = media_config.icon_show.get();
        self.show_label = media_config.label_show.get();
        self.label_max_length = media_config.label_max_length.get();
        self.visibility_mode = media_config.visibility_mode.get();
        self.bar_button_visible.set(!self.is_rich_mode());
        self.sync_visibility();
    }

    pub(super) fn sync_visibility(&mut self) {
        self.is_visible = should_be_visible(
            self.visibility_mode,
            self.has_player,
            self.playback_state,
            &self.title,
        );
    }

    pub(super) fn refresh_from_player(&mut self, media_config: &MediaConfig, player: &Player) {
        self.has_player = true;
        self.title = player.metadata.title.get();
        self.artist = player.metadata.artist.get();
        self.album = player.metadata.album.get();
        self.playback_state = player.playback_state.get();
        self.length = player.metadata.length.get();
        self.position = player.position.get();
        self.can_go_previous = player.can_go_previous.get();
        self.can_go_next = player.can_go_next.get();

        let label = helpers::build_label(media_config, player);
        self.label = label.clone();
        self.bar_button.emit(BarButtonInput::SetLabel(label));

        let icon = helpers::build_icon(media_config, player);
        self.icon_name = icon.clone();
        self.bar_button.emit(BarButtonInput::SetIcon(icon));

        self.tooltip = build_tooltip(&self.title, &self.artist, &self.album);
        self.update_artwork(player.metadata.cover_art.get());
        self.sync_visibility();
    }

    pub(super) fn clear_player(&mut self, media_config: &MediaConfig) {
        self.has_player = false;
        self.title.clear();
        self.artist.clear();
        self.album.clear();
        self.tooltip = None;
        self.playback_state = PlaybackState::Stopped;
        self.position = Duration::ZERO;
        self.length = None;
        self.can_go_previous = false;
        self.can_go_next = false;

        let fallback_icon = media_config.icon_name.get();
        self.label = String::from("--");
        self.icon_name = fallback_icon.clone();
        self.bar_button
            .emit(BarButtonInput::SetLabel(String::from("--")));
        self.bar_button.emit(BarButtonInput::SetIcon(fallback_icon));
        self.update_artwork(None);
        self.sync_visibility();
    }

    pub(super) fn refresh_metadata(&mut self, media_config: &MediaConfig, player: &Player) {
        self.title = player.metadata.title.get();
        self.artist = player.metadata.artist.get();
        self.album = player.metadata.album.get();
        self.length = player.metadata.length.get();

        let label = helpers::build_label(media_config, player);
        self.label = label.clone();
        self.bar_button.emit(BarButtonInput::SetLabel(label));

        self.tooltip = build_tooltip(&self.title, &self.artist, &self.album);
        self.update_artwork(player.metadata.cover_art.get());
        self.sync_visibility();
    }

    pub(super) fn update_artwork(&mut self, next_cover: Option<String>) {
        if self.cover_art == next_cover && (next_cover.is_none() || self.cover_texture.is_some()) {
            return;
        }
        self.cover_art = next_cover;
        self.cover_texture = self
            .cover_art
            .as_deref()
            .and_then(|path| dd_helpers::load_square_artwork_texture(path, BAR_ART_TEXTURE_PX));
    }

    pub(super) fn fire_player_command<F, Fut>(
        &self,
        sender: &ComponentSender<Self>,
        action: F,
        label: &'static str,
    ) where
        F: FnOnce(Arc<Player>) -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), wayle_media::Error>> + Send,
    {
        let Some(player) = self.media.active_player() else {
            return;
        };
        sender.oneshot_command(async move {
            if let Err(err) = action(player).await {
                tracing::warn!(error = %err, "{label}");
            }
            MediaCmd::Noop
        });
    }
}

fn build_tooltip(title: &str, artist: &str, album: &str) -> Option<String> {
    if !has_meaningful_title(title) {
        return None;
    }
    let mut parts = vec![title.to_string()];
    if has_meaningful_title(artist) {
        parts.push(artist.to_string());
    }
    if has_meaningful_title(album) {
        parts.push(album.to_string());
    }
    Some(parts.join(" • "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_hide_when_idle_keeps_paused_with_title() {
        assert!(!should_be_visible(
            MediaVisibilityMode::HideWhenIdle,
            false,
            PlaybackState::Stopped,
            "",
        ));
        assert!(!should_be_visible(
            MediaVisibilityMode::HideWhenIdle,
            true,
            PlaybackState::Stopped,
            "Iced Tea",
        ));
        assert!(!should_be_visible(
            MediaVisibilityMode::HideWhenIdle,
            true,
            PlaybackState::Paused,
            "Unknown",
        ));
        assert!(should_be_visible(
            MediaVisibilityMode::HideWhenIdle,
            true,
            PlaybackState::Paused,
            "Iced Tea",
        ));
        assert!(should_be_visible(
            MediaVisibilityMode::HideWhenIdle,
            true,
            PlaybackState::Playing,
            "",
        ));
    }

    #[test]
    fn visibility_only_when_playing_hides_paused() {
        assert!(!should_be_visible(
            MediaVisibilityMode::OnlyWhenPlaying,
            true,
            PlaybackState::Paused,
            "Iced Tea",
        ));
        assert!(should_be_visible(
            MediaVisibilityMode::OnlyWhenPlaying,
            true,
            PlaybackState::Playing,
            "Iced Tea",
        ));
    }

    #[test]
    fn visibility_always_and_no_player() {
        assert!(should_be_visible(
            MediaVisibilityMode::Always,
            false,
            PlaybackState::Stopped,
            "",
        ));
        assert!(!should_be_visible(
            MediaVisibilityMode::HideWhenNoPlayer,
            false,
            PlaybackState::Stopped,
            "",
        ));
        assert!(should_be_visible(
            MediaVisibilityMode::HideWhenNoPlayer,
            true,
            PlaybackState::Stopped,
            "",
        ));
    }
}
