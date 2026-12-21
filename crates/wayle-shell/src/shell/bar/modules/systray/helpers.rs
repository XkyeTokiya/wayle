use glob::Pattern;
use gtk4::{
    self as gtk,
    prelude::{Cast, WidgetExt},
};
use wayle_config::schemas::modules::{SystrayConfig, TrayItemOverride};
use wayle_systray::core::item::TrayItem;

pub(crate) const MIN_OVERFLOW_COLUMNS: u32 = 1;
pub(crate) const MAX_OVERFLOW_COLUMNS: u32 = 10;

fn matches_patterns(id: &str, title: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|pattern| {
        let Ok(glob) = Pattern::new(pattern) else {
            return false;
        };
        glob.matches(id) || glob.matches(title)
    })
}

pub(crate) fn is_blacklisted(item: &TrayItem, config: &SystrayConfig) -> bool {
    let blacklist = config.blacklist.get();
    let id = item.id.get();
    let title = item.title.get();

    matches_patterns(&id, &title, &blacklist)
}

pub(crate) fn is_pinned(item: &TrayItem, config: &SystrayConfig) -> bool {
    let pinned = config.pinned.get();
    let id = item.id.get();
    let title = item.title.get();

    matches_patterns(&id, &title, &pinned)
}

pub(crate) fn clamp_overflow_columns(columns: u32) -> usize {
    columns.clamp(MIN_OVERFLOW_COLUMNS, MAX_OVERFLOW_COLUMNS) as usize
}

/// Toggles an item's membership in the `pinned` allowlist.
///
/// If any existing pattern matches `item_id` or `item_title`, all matching
/// patterns are removed (collapsing the item). Otherwise, `item_id` (falling
/// back to `item_title` when empty) is appended (pinning the item).
pub(crate) fn toggle_pinned_entry(
    current: &[String],
    item_id: &str,
    item_title: &str,
) -> Vec<String> {
    let is_currently_pinned = matches_patterns(item_id, item_title, current);

    if is_currently_pinned {
        current
            .iter()
            .filter(|pattern| {
                let Ok(glob) = Pattern::new(pattern) else {
                    return true;
                };
                !(glob.matches(item_id) || glob.matches(item_title))
            })
            .cloned()
            .collect()
    } else {
        let mut next = current.to_vec();
        let key = if !item_id.is_empty() {
            item_id
        } else {
            item_title
        };
        if !key.is_empty() {
            next.push(key.to_string());
        }
        next
    }
}

pub(crate) fn format_item_tooltip(
    title: &str,
    id: &str,
    collapse_enabled: bool,
    is_pinned: bool,
) -> Option<String> {
    let label = if !title.is_empty() { title } else { id };
    if label.is_empty() {
        return None;
    }

    if !collapse_enabled {
        return Some(label.to_string());
    }

    let hint = if is_pinned {
        "Shift+点击 收起到菜单"
    } else {
        "Shift+点击 固定到栏上"
    };
    Some(format!("{label}\n{hint}"))
}

pub(crate) fn detect_popover_position(widget: &gtk::Widget) -> gtk::PositionType {
    let Some(window) = widget.root().and_then(|r| r.downcast::<gtk::Window>().ok()) else {
        return gtk::PositionType::Bottom;
    };

    if window.has_css_class("bottom") {
        gtk::PositionType::Top
    } else if window.has_css_class("left") {
        gtk::PositionType::Right
    } else if window.has_css_class("right") {
        gtk::PositionType::Left
    } else {
        gtk::PositionType::Bottom
    }
}

pub(crate) fn chevron_icon_name(position: gtk::PositionType) -> &'static str {
    match position {
        gtk::PositionType::Top => "ld-chevron-up-symbolic",
        gtk::PositionType::Right => "ld-chevron-right-symbolic",
        gtk::PositionType::Left => "ld-chevron-left-symbolic",
        _ => "ld-chevron-down-symbolic",
    }
}

pub(crate) fn find_override<'a>(
    item: &TrayItem,
    overrides: &'a [TrayItemOverride],
) -> Option<&'a TrayItemOverride> {
    let id = item.id.get();
    let title = item.title.get();

    overrides.iter().find(|o| {
        let Ok(glob) = Pattern::new(&o.name) else {
            return false;
        };
        glob.matches(&id) || glob.matches(&title)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pattern_matches_exact() {
        let pattern = Pattern::new("discord").unwrap();
        assert!(pattern.matches("discord"));
        assert!(!pattern.matches("Discord"));
    }

    #[test]
    fn pattern_matches_wildcard() {
        let pattern = Pattern::new("*discord*").unwrap();
        assert!(pattern.matches("discord"));
        assert!(pattern.matches("com.discord.Discord"));
        assert!(pattern.matches("discord-canary"));
    }

    #[test]
    fn pattern_case_sensitive() {
        let pattern = Pattern::new("*Discord*").unwrap();
        assert!(pattern.matches("Discord"));
        assert!(!pattern.matches("discord"));
    }

    #[test]
    fn toggle_pinned_adds_id_when_missing() {
        let current = vec!["miyu".to_string()];
        let next = toggle_pinned_entry(&current, "vicinae", "Vicinae");
        assert_eq!(next, vec!["miyu", "vicinae"]);
    }

    #[test]
    fn toggle_pinned_falls_back_to_title_when_id_empty() {
        let current = vec![];
        let next = toggle_pinned_entry(&current, "", "Custom App");
        assert_eq!(next, vec!["Custom App"]);
    }

    #[test]
    fn toggle_pinned_removes_matching_patterns_including_globs() {
        let current = vec!["miyu".to_string(), "*discord*".to_string()];
        let next = toggle_pinned_entry(&current, "com.discord.Discord", "Discord");
        assert_eq!(next, vec!["miyu"]);
    }

    #[test]
    fn clamp_overflow_columns_bounds() {
        assert_eq!(clamp_overflow_columns(0), 1);
        assert_eq!(clamp_overflow_columns(4), 4);
        assert_eq!(clamp_overflow_columns(99), 10);
    }

    #[test]
    fn tooltip_includes_hint_when_collapse_enabled() {
        assert_eq!(
            format_item_tooltip("Miyu", "miyu", false, false).as_deref(),
            Some("Miyu")
        );
        assert_eq!(
            format_item_tooltip("Miyu", "miyu", true, true).as_deref(),
            Some("Miyu\nShift+点击 收起到菜单")
        );
        assert_eq!(
            format_item_tooltip("", "miyu", true, false).as_deref(),
            Some("miyu\nShift+点击 固定到栏上")
        );
    }
}
