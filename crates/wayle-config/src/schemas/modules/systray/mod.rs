use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};
use wayle_derive::wayle_config;

use crate::{
    ConfigProperty,
    docs::{ConfigGroup, GroupDefaults, ModuleInfo, ModuleInfoProvider},
    schemas::styling::{ColorValue, CssToken, ScaleFactor, Spacing},
};

/// System tray icons via the StatusNotifierItem protocol.
#[wayle_config(bar_container, i18n_prefix = "settings-modules-systray")]
pub struct SystrayConfig {
    /// Scale multiplier for tray item icons.
    #[serde(rename = "icon-scale")]
    #[default(ScaleFactor::new(1.0))]
    pub icon_scale: ConfigProperty<ScaleFactor>,

    /// Gap between tray items.
    #[serde(rename = "item-gap")]
    #[default(Spacing::new(0.25))]
    pub item_gap: ConfigProperty<Spacing>,

    /// Padding at the ends of the container.
    ///
    /// Applies to left/right edges for horizontal bars, or top/bottom edges
    /// for vertical bars.
    #[serde(rename = "internal-padding")]
    #[default(Spacing::new(0.5))]
    pub internal_padding: ConfigProperty<Spacing>,

    /// Glob patterns for tray items to hide completely.
    ///
    /// Matches against item ID or title.
    /// Example: `["*discord*", "Steam"]`
    #[default(Vec::new())]
    pub blacklist: ConfigProperty<Vec<String>>,

    /// Collapse unpinned tray items into an overflow popover.
    ///
    /// When enabled, only items matching `pinned` stay visible on the bar;
    /// all other non-blacklisted items are placed in the overflow menu.
    #[serde(rename = "collapse-enabled")]
    #[default(false)]
    pub collapse_enabled: ConfigProperty<bool>,

    /// Glob patterns for tray items kept pinned on the bar.
    ///
    /// Only used when `collapse-enabled` is `true`. Matches against item ID
    /// or title. New applications not listed here appear in the overflow menu.
    #[default(Vec::new())]
    pub pinned: ConfigProperty<Vec<String>>,

    /// Maximum number of tray icons per row in the overflow menu grid.
    ///
    /// Values are clamped to `1..=10` at runtime.
    #[serde(rename = "overflow-columns")]
    #[default(4)]
    pub overflow_columns: ConfigProperty<u32>,

    /// Custom icon and color overrides.
    ///
    /// First matching override wins. Supports glob patterns.
    ///
    /// ```toml
    /// [[module.systray.overrides]]
    /// name = "*discord*"
    /// icon = "si-discord-symbolic"
    /// color = "blue"
    /// ```
    #[default(Vec::new())]
    pub overrides: ConfigProperty<Vec<TrayItemOverride>>,

    /// Display border around container.
    #[serde(rename = "border-show")]
    #[default(false)]
    pub border_show: ConfigProperty<bool>,

    /// Border color token.
    #[serde(rename = "border-color")]
    #[default(ColorValue::Token(CssToken::BorderAccent))]
    pub border_color: ConfigProperty<ColorValue>,

    /// Container background color token.
    #[serde(rename = "button-bg-color")]
    #[default(ColorValue::Token(CssToken::BgSurfaceElevated))]
    pub button_bg_color: ConfigProperty<ColorValue>,
}

impl ModuleInfoProvider for SystrayConfig {
    fn module_info() -> ModuleInfo {
        ModuleInfo {
            name: String::from("systray"),
            schema: || schema_for!(SystrayConfig),
            layout_id: Some(String::from("systray")),
            array_entry: false,
        }
    }

    fn groups() -> Vec<ConfigGroup> {
        GroupDefaults::standard()
    }
}

/// Custom icon and color override for tray items matching a pattern.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TrayItemOverride {
    /// Glob pattern to match against item ID or title.
    ///
    /// Examples: `"discord"`, `"*Discord*"`, `"org.kde.*"`
    pub name: String,
    /// Custom icon name (symbolic icon).
    pub icon: Option<String>,
    /// Custom icon color.
    pub color: Option<ColorValue>,
}

crate::register_module!(SystrayConfig);
