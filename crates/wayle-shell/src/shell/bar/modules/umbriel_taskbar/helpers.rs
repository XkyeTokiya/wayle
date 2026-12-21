//! Pure helpers for filtering, sorting, icon matching, labels, and tooltips.

use std::collections::{BTreeMap, HashMap};

use relm4::gtk::{self, gio, prelude::*};
use wayle_config::schemas::modules::{TaskbarLabelSource, TaskbarWorkspaceScope};

use crate::{
    glob,
    services::umbriel::{UmbrielWindow, UmbrielWorkspace},
    shell::bar::icons::DEFAULT_APP_ICON_MAP,
};

const TITLE_PREFIX: &str = "title:";
const APP_PREFIX: &str = "app:";
const COMMON_APP_SUFFIXES: &[&str] = &["-app", "-desktop", "-launcher"];

pub(super) struct FilterContext<'a> {
    pub monitor_specific: bool,
    pub bar_monitor: Option<&'a str>,
    pub workspace_scope: TaskbarWorkspaceScope,
    pub show_minimized: bool,
}

/// Filters and deterministically orders windows for a bar instance.
pub(super) fn collect_displayed(
    mut windows: Vec<UmbrielWindow>,
    workspaces: &[UmbrielWorkspace],
    ctx: &FilterContext<'_>,
) -> Vec<UmbrielWindow> {
    let ws_by_id: HashMap<&str, &UmbrielWorkspace> =
        workspaces.iter().map(|ws| (ws.id.as_str(), ws)).collect();

    if ctx.monitor_specific
        && let Some(monitor) = ctx.bar_monitor
    {
        windows.retain(|win| win.output == monitor);
    }

    if !ctx.show_minimized {
        windows.retain(|win| !win.minimized);
    }

    if matches!(ctx.workspace_scope, TaskbarWorkspaceScope::Current) {
        windows.retain(|win| {
            ws_by_id
                .get(win.workspace.as_str())
                .is_some_and(|ws| ws.active)
        });
    }

    windows.sort_by(|a, b| {
        let a_ws = ws_by_id.get(a.workspace.as_str());
        let b_ws = ws_by_id.get(b.workspace.as_str());
        let a_ws_key = a_ws
            .map(|ws| (0u8, ws.output.as_str(), ws.index))
            .unwrap_or((1u8, a.output.as_str(), u32::MAX));
        let b_ws_key = b_ws
            .map(|ws| (0u8, ws.output.as_str(), ws.index))
            .unwrap_or((1u8, b.output.as_str(), u32::MAX));
        a_ws_key
            .cmp(&b_ws_key)
            .then_with(|| a.floating.cmp(&b.floating))
            .then_with(|| {
                if a.floating {
                    (a.x, a.y).cmp(&(b.x, b.y))
                } else {
                    (a.column, a.row, a.tab_index).cmp(&(b.column, b.row, b.tab_index))
                }
            })
            .then_with(|| a.id.cmp(&b.id))
    });

    windows
}

/// Picks the display label text and truncates it cleanly by character count.
pub(super) fn label_for(
    window: &UmbrielWindow,
    source: TaskbarLabelSource,
    max_length: u32,
) -> String {
    let raw = match source {
        TaskbarLabelSource::Title => {
            if !window.title.is_empty() {
                window.title.as_str()
            } else {
                window.app_id.as_str()
            }
        }
        TaskbarLabelSource::AppId => {
            if !window.app_id.is_empty() {
                window.app_id.as_str()
            } else {
                window.title.as_str()
            }
        }
    };
    truncate_chars(raw, max_length as usize)
}

/// Truncates `text` to at most `max_chars` Unicode scalar values, appending `…`.
pub(super) fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return text.to_string();
    }
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let mut out: String = text.chars().take(keep).collect();
    out.push('…');
    out
}

/// Formats tooltip text combining `app_id` and `title` without duplication.
pub(super) fn tooltip_for(window: &UmbrielWindow) -> Option<String> {
    match (window.app_id.trim(), window.title.trim()) {
        ("", "") => None,
        (app, "") => Some(app.to_string()),
        ("", title) => Some(title.to_string()),
        (app, title) if app == title => Some(title.to_string()),
        (app, title) => Some(format!("{app} — {title}")),
    }
}

/// Checks user-defined `app-icon-map` overrides (`title:` or `app:` prefix).
pub(super) fn resolve_user_icon_override(
    app_id: &str,
    title: &str,
    user_map: &BTreeMap<String, String>,
) -> Option<String> {
    let (title_entries, app_entries): (Vec<_>, Vec<_>) = user_map
        .iter()
        .partition(|(pattern, _)| pattern.starts_with(TITLE_PREFIX));

    if !title.is_empty()
        && let Some(icon) = match_prefixed(&title_entries, TITLE_PREFIX, title)
    {
        return Some(icon.to_string());
    }

    if !app_id.is_empty()
        && let Some(icon) = match_prefixed(&app_entries, APP_PREFIX, app_id)
    {
        return Some(icon.to_string());
    }

    None
}

/// Resolves the fallback symbolic icon from the built-in map or user fallback string.
pub(super) fn resolve_fallback_icon(app_id: &str, fallback: &str) -> String {
    if !app_id.is_empty()
        && let Some(icon) = glob::find_match(DEFAULT_APP_ICON_MAP.iter().copied(), app_id)
    {
        return icon.to_string();
    }
    fallback.to_string()
}

/// Generates normalized desktop entry lookup candidates from a window's `app_id`.
pub(super) fn desktop_candidates(app_id: &str) -> Vec<String> {
    let trimmed = app_id.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let mut candidates = Vec::new();
    let mut push_unique = |value: &str| {
        if !value.is_empty() && !candidates.iter().any(|existing| existing == value) {
            candidates.push(value.to_string());
        }
    };

    push_unique(trimmed);
    let lower = trimmed.to_lowercase();
    push_unique(&lower);

    for suffix in COMMON_APP_SUFFIXES {
        if let Some(stem) = lower.strip_suffix(suffix) {
            push_unique(stem);
        }
    }

    candidates
}

/// Looks up a real application icon from installed `.desktop` entries and validates
/// it against the active GTK icon theme so broken icon names fall back cleanly.
pub(super) fn lookup_desktop_icon(app_id: &str, icon_theme: Option<&gtk::IconTheme>) -> Option<gio::Icon> {
    let candidates = desktop_candidates(app_id);
    if candidates.is_empty() {
        return None;
    }

    for candidate in &candidates {
        let desktop_id = format!("{candidate}.desktop");
        if let Some(app_info) = gio_unix::DesktopAppInfo::new(&desktop_id)
            && let Some(icon) = validated_app_icon(&app_info, icon_theme)
        {
            return Some(icon);
        }
    }

    let all_apps = gio::AppInfo::all();
    for app_info in all_apps {
        let Ok(desktop_app) = app_info.downcast::<gio_unix::DesktopAppInfo>() else {
            continue;
        };

        let wm_class_match = desktop_app
            .startup_wm_class()
            .is_some_and(|wm| {
                let wm_lower = wm.to_lowercase();
                candidates.iter().any(|c| c.to_lowercase() == wm_lower)
            });

        let id_match = desktop_app.id().is_some_and(|id| {
            let id_lower = id.to_lowercase();
            let stem = id_lower.strip_suffix(".desktop").unwrap_or(&id_lower);
            candidates.iter().any(|c| c.to_lowercase() == stem)
        });

        if (wm_class_match || id_match)
            && let Some(icon) = validated_app_icon(&desktop_app, icon_theme)
        {
            return Some(icon);
        }
    }

    None
}

fn validated_app_icon(
    app_info: &gio_unix::DesktopAppInfo,
    icon_theme: Option<&gtk::IconTheme>,
) -> Option<gio::Icon> {
    let icon = app_info.icon()?;

    if let Some(themed) = icon.downcast_ref::<gio::ThemedIcon>() {
        if let Some(theme) = icon_theme {
            if let Some(valid_name) = themed
                .names()
                .into_iter()
                .find(|name| theme.has_icon(name.as_str()))
            {
                return Some(gio::ThemedIcon::new(valid_name.as_str()).upcast());
            }
            return None;
        }
        return Some(icon);
    }

    if let Some(file_icon) = icon.downcast_ref::<gio::FileIcon>() {
        return file_icon
            .file()
            .path()
            .is_some_and(|path| path.exists())
            .then_some(icon);
    }

    Some(icon)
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

    fn ws(id: &str, output: &str, index: u32, active: bool) -> UmbrielWorkspace {
        UmbrielWorkspace {
            id: id.into(),
            name: index.to_string(),
            named: false,
            index,
            output: output.into(),
            active,
            focused: active,
            occupied: true,
            urgent: false,
            window_count: 1,
            layout: "scrolling".into(),
            previous: false,
            persistent: false,
            focused_window: String::new(),
        }
    }

    fn win(
        id: &str,
        app_id: &str,
        title: &str,
        output: &str,
        workspace: &str,
        minimized: bool,
    ) -> UmbrielWindow {
        UmbrielWindow {
            id: id.into(),
            app_id: app_id.into(),
            title: title.into(),
            output: output.into(),
            workspace: workspace.into(),
            active: false,
            focused: false,
            urgent: false,
            visible: true,
            floating: false,
            minimized,
            column: 0,
            row: 0,
            tab_index: -1,
            x: 0,
            y: 0,
        }
    }

    #[test]
    fn filters_by_monitor_scope_and_minimized() {
        let workspaces = vec![
            ws("ws-1", "DP-3", 1, false),
            ws("ws-2", "DP-3", 2, true),
            ws("ws-3", "eDP-1", 1, true),
        ];
        let windows = vec![
            win("b", "kitty", "shell", "DP-3", "ws-2", false),
            win("a", "firefox", "docs", "DP-3", "ws-2", true),
            win("c", "QQ", "QQ", "DP-3", "ws-1", false),
            win("d", "code", "editor", "eDP-1", "ws-3", false),
        ];

        let current = collect_displayed(
            windows.clone(),
            &workspaces,
            &FilterContext {
                monitor_specific: true,
                bar_monitor: Some("DP-3"),
                workspace_scope: TaskbarWorkspaceScope::Current,
                show_minimized: false,
            },
        );
        assert_eq!(
            current.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(),
            vec!["b"]
        );

        let all = collect_displayed(
            windows,
            &workspaces,
            &FilterContext {
                monitor_specific: true,
                bar_monitor: Some("DP-3"),
                workspace_scope: TaskbarWorkspaceScope::All,
                show_minimized: true,
            },
        );
        assert_eq!(
            all.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(),
            vec!["c", "a", "b"]
        );
    }

    #[test]
    fn sorts_by_layout_order_instead_of_random_id() {
        let workspaces = vec![ws("ws-1", "DP-3", 1, true)];
        let mut faugus = win("b28a", "faugus", "Faugus", "DP-3", "ws-1", false);
        faugus.column = 0;
        let mut arknights = win("27f6", "arknights.exe", "明日方舟", "DP-3", "ws-1", false);
        arknights.column = 1;
        let mut helium = win("e996", "Helium", "Bilibili", "DP-3", "ws-1", false);
        helium.column = 2;
        let mut float_right = win("0001", "pip", "PiP", "DP-3", "ws-1", false);
        float_right.floating = true;
        float_right.x = 1200;
        let mut float_left = win("ffff", "calc", "Calc", "DP-3", "ws-1", false);
        float_left.floating = true;
        float_left.x = 200;

        let sorted = collect_displayed(
            vec![helium, float_right, arknights, faugus, float_left],
            &workspaces,
            &FilterContext {
                monitor_specific: true,
                bar_monitor: Some("DP-3"),
                workspace_scope: TaskbarWorkspaceScope::Current,
                show_minimized: true,
            },
        );
        assert_eq!(
            sorted.iter().map(|w| w.id.as_str()).collect::<Vec<_>>(),
            vec!["b28a", "27f6", "e996", "ffff", "0001"]
        );
    }

    #[test]
    fn truncates_and_formats_tooltip() {
        assert_eq!(truncate_chars("你好世界ABC", 5), "你好世界…");
        assert_eq!(truncate_chars("short", 0), "short");

        let same = win("1", "QQ", "QQ", "DP-3", "ws-1", false);
        assert_eq!(tooltip_for(&same).as_deref(), Some("QQ"));

        let diff = win("2", "kitty", "fish", "DP-3", "ws-1", false);
        assert_eq!(tooltip_for(&diff).as_deref(), Some("kitty — fish"));
    }

    #[test]
    fn resolves_custom_icon_override_and_fallback() {
        let mut map = BTreeMap::new();
        map.insert(String::from("title:*YouTube*"), String::from("ld-play-symbolic"));
        map.insert(String::from("app:*kitty*"), String::from("ld-terminal-symbolic"));

        assert_eq!(
            resolve_user_icon_override("firefox", "Music - YouTube", &map).as_deref(),
            Some("ld-play-symbolic")
        );
        assert_eq!(
            resolve_user_icon_override("kitty", "fish", &map).as_deref(),
            Some("ld-terminal-symbolic")
        );
        assert!(resolve_user_icon_override("unknown-app", "window", &map).is_none());
        assert_eq!(resolve_fallback_icon("unknown-app", "fallback"), "fallback");
    }

    #[test]
    fn builds_normalized_desktop_candidates() {
        assert_eq!(
            desktop_candidates("antigravity-app"),
            vec!["antigravity-app", "antigravity"]
        );
        assert_eq!(desktop_candidates("QQ"), vec!["QQ", "qq"]);
        assert_eq!(
            desktop_candidates("io.github.Faugus.faugus-launcher"),
            vec![
                "io.github.Faugus.faugus-launcher",
                "io.github.faugus.faugus-launcher",
                "io.github.faugus.faugus",
            ]
        );
    }
}
