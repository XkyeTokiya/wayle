//! Pure helpers: filtering, label rendering, workspace-map lookup, icon matching,
//! and CSS class naming for Umbriel workspaces.

use std::collections::BTreeMap;

use wayle_config::schemas::modules::{LabelStrategy, WorkspaceStyle};

use crate::{
    glob,
    services::umbriel::UmbrielWorkspace,
    shell::bar::icons::DEFAULT_APP_ICON_MAP,
};

const TITLE_PREFIX: &str = "title:";
const APP_PREFIX: &str = "app:";

pub(super) struct FilterContext<'a> {
    pub monitor_specific: bool,
    pub bar_monitor: Option<&'a str>,
    pub min_workspace_count: u32,
    pub show_empty: bool,
    pub ignore_patterns: &'a [String],
}

/// Filters and orders workspaces for display on a bar instance.
pub(super) fn collect_displayed(
    mut workspaces: Vec<UmbrielWorkspace>,
    ctx: &FilterContext<'_>,
) -> Vec<UmbrielWorkspace> {
    if ctx.monitor_specific
        && let Some(monitor) = ctx.bar_monitor
    {
        workspaces.retain(|ws| ws.output == monitor);
    }

    workspaces.retain(|ws| {
        if is_ignored(ws, ctx.ignore_patterns) {
            return false;
        }
        if ctx.show_empty || ws.active || ws.focused || ws.occupied || ws.urgent || ws.persistent {
            return true;
        }
        ctx.min_workspace_count > 0 && ws.index <= ctx.min_workspace_count
    });

    workspaces.sort_by(|a, b| a.output.cmp(&b.output).then_with(|| a.index.cmp(&b.index)));
    workspaces
}

/// Renders the label for a workspace per the configured strategy.
pub(super) fn label_for(ws: &UmbrielWorkspace, strategy: LabelStrategy) -> Option<String> {
    let explicit_name = ws.named.then_some(ws.name.as_str());
    match strategy {
        LabelStrategy::Index => Some(ws.index.to_string()),
        LabelStrategy::NameOrIndex => {
            Some(explicit_name.map(String::from).unwrap_or_else(|| ws.index.to_string()))
        }
        LabelStrategy::NameOnly => explicit_name.map(String::from),
        LabelStrategy::IndexAndName => match explicit_name {
            Some(name) => Some(format!("{}: {name}", ws.index)),
            None => Some(ws.index.to_string()),
        },
    }
}

/// Looks up a per-workspace style override by explicit name, display name, index, or id.
pub(super) fn workspace_style<'a>(
    ws: &UmbrielWorkspace,
    map: &'a BTreeMap<String, WorkspaceStyle>,
) -> Option<&'a WorkspaceStyle> {
    map.get(&ws.name)
        .or_else(|| map.get(&ws.index.to_string()))
        .or_else(|| map.get(&ws.id))
}

/// CSS class identifying a workspace button by its Umbriel id, e.g. `ws-id-ws-7`.
pub(super) fn workspace_id_css_class(id: &str) -> String {
    format!("ws-id-{}", sanitize_css_ident(id))
}

/// CSS class identifying a workspace button by name/index, e.g. `ws-name-web`.
pub(super) fn workspace_name_css_class(name: &str) -> String {
    format!("ws-name-{}", sanitize_css_ident(name))
}

fn sanitize_css_ident(raw: &str) -> String {
    raw.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn is_ignored(ws: &UmbrielWorkspace, patterns: &[String]) -> bool {
    let idx_str = ws.index.to_string();
    patterns.iter().any(|pattern| {
        glob::matches(pattern, &ws.name)
            || glob::matches(pattern, &idx_str)
            || glob::matches(pattern, &ws.id)
    })
}

/// Resolves the icon name for a window using the configured icon map.
pub(super) fn resolve_app_icon(
    app_id: &str,
    title: &str,
    user_map: &BTreeMap<String, String>,
    fallback: &str,
) -> String {
    let (title_entries, app_entries): (Vec<_>, Vec<_>) = user_map
        .iter()
        .partition(|(pattern, _)| pattern.starts_with(TITLE_PREFIX));

    if !title.is_empty()
        && let Some(icon) = match_prefixed(&title_entries, TITLE_PREFIX, title)
    {
        return icon.to_string();
    }

    if app_id.is_empty() {
        return fallback.to_string();
    }

    if let Some(icon) = match_prefixed(&app_entries, APP_PREFIX, app_id) {
        return icon.to_string();
    }

    if let Some(icon) = glob::find_match(DEFAULT_APP_ICON_MAP.iter().copied(), app_id) {
        return icon.to_string();
    }

    fallback.to_string()
}

fn match_prefixed<'a>(
    entries: &[(&'a String, &'a String)],
    prefix: &str,
    query: &str,
) -> Option<&'a str> {
    let candidates = entries.iter().map(|(pattern, icon)| {
        let stripped = pattern.strip_prefix(prefix).unwrap_or(pattern);
        (stripped, icon.as_str())
    });

    glob::find_match(candidates, query)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ws(id: &str, output: &str, index: u32, name: &str, named: bool, active: bool, occupied: bool) -> UmbrielWorkspace {
        UmbrielWorkspace {
            id: id.into(),
            name: name.into(),
            named,
            index,
            output: output.into(),
            active,
            focused: active,
            occupied,
            urgent: false,
            window_count: usize::from(occupied),
            layout: "scrolling".into(),
            previous: false,
            persistent: false,
            focused_window: String::new(),
        }
    }

    #[test]
    fn filters_by_monitor_and_min_count() {
        let list = vec![
            ws("ws-1", "DP-3", 1, "1", false, true, true),
            ws("ws-2", "DP-3", 2, "2", false, false, false),
            ws("ws-3", "DP-3", 3, "3", false, false, false),
            ws("ws-4", "eDP-1", 1, "1", false, true, true),
        ];
        let ctx = FilterContext {
            monitor_specific: true,
            bar_monitor: Some("DP-3"),
            min_workspace_count: 2,
            show_empty: false,
            ignore_patterns: &[],
        };
        let shown = collect_displayed(list.clone(), &ctx);
        let ids: Vec<_> = shown.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(ids, vec!["ws-1", "ws-2"]);

        let show_empty_ctx = FilterContext {
            monitor_specific: true,
            bar_monitor: Some("DP-3"),
            min_workspace_count: 0,
            show_empty: true,
            ignore_patterns: &[],
        };
        let shown_empty = collect_displayed(list, &show_empty_ctx);
        let empty_ids: Vec<_> = shown_empty.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(empty_ids, vec!["ws-1", "ws-2", "ws-3"]);
    }

    #[test]
    fn ignores_matching_pattern_and_formats_labels() {
        let unnamed = ws("ws-1", "DP-3", 1, "1", false, true, true);
        let named = ws("ws-2", "DP-3", 2, "web", true, false, true);

        assert_eq!(label_for(&unnamed, LabelStrategy::NameOrIndex).as_deref(), Some("1"));
        assert_eq!(label_for(&unnamed, LabelStrategy::NameOnly), None);
        assert_eq!(label_for(&named, LabelStrategy::NameOrIndex).as_deref(), Some("web"));
        assert_eq!(label_for(&named, LabelStrategy::IndexAndName).as_deref(), Some("2: web"));

        let ctx = FilterContext {
            monitor_specific: false,
            bar_monitor: None,
            min_workspace_count: 0,
            show_empty: false,
            ignore_patterns: &[String::from("web")],
        };
        let shown = collect_displayed(vec![unnamed, named], &ctx);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].id, "ws-1");
    }
}
