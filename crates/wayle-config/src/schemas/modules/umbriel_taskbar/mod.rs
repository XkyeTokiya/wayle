//! Umbriel taskbar module configuration.

use std::collections::BTreeMap;

use schemars::schema_for;
use wayle_derive::{wayle_config, wayle_enum};

use crate::{
    ConfigProperty,
    docs::{ConfigGroup, GroupDefaults, ModuleInfo, ModuleInfoProvider},
    schemas::styling::{ColorValue, CssToken, ScaleFactor, Spacing},
};

/// Which workspaces contribute windows to the taskbar.
#[wayle_enum(default)]
pub enum TaskbarWorkspaceScope {
    /// Show only windows on each output's active workspace.
    #[default]
    Current,
    /// Show windows from all workspaces.
    All,
}

/// Content rendered inside each taskbar window button.
#[wayle_enum(default)]
pub enum TaskbarDisplayMode {
    /// Show only the application icon.
    #[default]
    IconOnly,
    /// Show the application icon followed by a truncated label.
    IconAndLabel,
    /// Show only the truncated label.
    LabelOnly,
}

/// Source text used when taskbar labels are visible.
#[wayle_enum(default)]
pub enum TaskbarLabelSource {
    /// Use the window title.
    #[default]
    Title,
    /// Use the application ID (falling back to window title if empty).
    AppId,
}

/// Umbriel window taskbar with click-to-focus buttons.
#[wayle_config(i18n_prefix = "settings-modules-umbriel-taskbar")]
pub struct UmbrielTaskbarConfig {
    /// Show only windows on this bar's monitor.
    #[serde(rename = "monitor-specific")]
    #[default(true)]
    pub monitor_specific: ConfigProperty<bool>,

    /// Which workspaces contribute windows (`current` or `all`).
    #[serde(rename = "workspace-scope")]
    #[default(TaskbarWorkspaceScope::Current)]
    pub workspace_scope: ConfigProperty<TaskbarWorkspaceScope>,

    /// Include minimized windows in the taskbar.
    #[serde(rename = "show-minimized")]
    #[default(true)]
    pub show_minimized: ConfigProperty<bool>,

    /// Display mode for each window button (`icon-only`, `icon-and-label`, or `label-only`).
    #[serde(rename = "display-mode")]
    #[default(TaskbarDisplayMode::IconOnly)]
    pub display_mode: ConfigProperty<TaskbarDisplayMode>,

    /// Text shown when labels are enabled (`title` or `app-id`).
    #[serde(rename = "label-source")]
    #[default(TaskbarLabelSource::Title)]
    pub label_source: ConfigProperty<TaskbarLabelSource>,

    /// Maximum label characters before truncation with ellipsis. Set to 0 to disable.
    #[serde(rename = "label-max-length")]
    #[default(18)]
    pub label_max_length: ConfigProperty<u32>,

    /// Gap between window buttons.
    #[serde(rename = "item-gap")]
    #[default(Spacing::new(0.3))]
    pub item_gap: ConfigProperty<Spacing>,

    /// Scale multiplier for taskbar icons (0.25-3.0).
    #[serde(rename = "icon-size")]
    #[default(ScaleFactor::default())]
    pub icon_size: ConfigProperty<ScaleFactor>,

    /// Scale multiplier for taskbar labels (0.25-3.0).
    #[serde(rename = "label-size")]
    #[default(ScaleFactor::default())]
    pub label_size: ConfigProperty<ScaleFactor>,

    /// Fallback icon for applications not matched by `app-icon-map` or defaults.
    #[serde(rename = "icon-fallback")]
    #[default(String::from("ld-app-window-symbolic"))]
    pub icon_fallback: ConfigProperty<String>,

    /// Application icon overrides with glob pattern support (`app:` or `title:` prefix).
    #[serde(rename = "app-icon-map")]
    #[default(BTreeMap::new())]
    pub app_icon_map: ConfigProperty<BTreeMap<String, String>>,

    /// Close the clicked window on middle-click.
    #[serde(rename = "middle-click-close")]
    #[default(true)]
    pub middle_click_close: ConfigProperty<bool>,

    /// Color accent for the focused window button.
    #[serde(rename = "active-color")]
    #[default(ColorValue::Token(CssToken::Accent))]
    pub active_color: ConfigProperty<ColorValue>,

    /// Color for inactive window buttons.
    #[serde(rename = "inactive-color")]
    #[default(ColorValue::Token(CssToken::FgMuted))]
    pub inactive_color: ConfigProperty<ColorValue>,

    /// Color accent for urgent window buttons.
    #[serde(rename = "urgent-color")]
    #[default(ColorValue::Token(CssToken::Red))]
    pub urgent_color: ConfigProperty<ColorValue>,

    /// Background color for the taskbar container.
    #[serde(rename = "container-bg-color")]
    #[default(ColorValue::Token(CssToken::BgSurfaceElevated))]
    pub container_bg_color: ConfigProperty<ColorValue>,

    /// Display border around the taskbar container.
    #[serde(rename = "border-show")]
    #[default(false)]
    pub border_show: ConfigProperty<bool>,

    /// Border color for the taskbar container.
    #[serde(rename = "border-color")]
    #[default(ColorValue::Token(CssToken::BorderDefault))]
    pub border_color: ConfigProperty<ColorValue>,
}

impl ModuleInfoProvider for UmbrielTaskbarConfig {
    fn module_info() -> ModuleInfo {
        ModuleInfo {
            name: String::from("umbriel-taskbar"),
            schema: || schema_for!(UmbrielTaskbarConfig),
            layout_id: Some(String::from("umbriel-taskbar")),
            array_entry: false,
        }
    }

    fn groups() -> Vec<ConfigGroup> {
        GroupDefaults::standard()
    }
}

crate::register_module!(UmbrielTaskbarConfig);
