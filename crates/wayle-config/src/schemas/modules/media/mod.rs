mod icons;

use std::collections::BTreeMap;

use schemars::schema_for;
use wayle_derive::{wayle_config, wayle_enum};

pub use self::icons::BUILTIN_MAPPINGS;
use crate::{
    ClickAction, ConfigProperty,
    docs::{ConfigGroup, GroupDefaults, ModuleInfo, ModuleInfoProvider},
    schemas::styling::{ColorValue, CssToken},
};

/// Now-playing title and playback controls for the active MPRIS player.
#[wayle_config(bar_button, i18n_prefix = "settings-modules-media")]
pub struct MediaConfig {
    /// Icon display mode.
    #[serde(rename = "icon-type")]
    #[default(MediaIconType::ApplicationMapped)]
    pub icon_type: ConfigProperty<MediaIconType>,

    /// Custom player-to-icon mappings for application-mapped mode.
    ///
    /// Keys are glob patterns matching MPRIS bus names, values are icon names
    /// from the installed icon set. These override built-in mappings when
    /// matched.
    ///
    /// ## Example
    ///
    /// ```toml
    /// [modules.media.player-icons]
    /// "*spotify*" = "si-spotify-symbolic"
    /// "*firefox*" = "ld-globe-symbolic"
    /// "*.mpv" = "ld-play-circle-symbolic"
    /// ```
    #[serde(rename = "player-icons")]
    #[default(BTreeMap::new())]
    pub player_icons: ConfigProperty<BTreeMap<String, String>>,

    /// Player bus name patterns to exclude from discovery. Requires a restart
    /// to take effect.
    ///
    /// ## Example
    ///
    /// ```toml
    /// [modules.media]
    /// players-ignored = ["*chromium*", "*discord*"]
    /// ```
    #[serde(rename = "players-ignored")]
    #[default(Vec::new())]
    pub players_ignored: ConfigProperty<Vec<String>>,

    /// Preferred player priority order as glob patterns matching bus names.
    ///
    /// When no player is manually selected, this determines which player
    /// becomes active. Patterns are checked in order; first match wins.
    /// If no pattern matches, the first playing player is selected.
    ///
    /// ## Example
    ///
    /// ```toml
    /// [modules.media]
    /// player-priority = ["*spotify*", "*firefox*"]
    /// ```
    #[serde(rename = "player-priority")]
    #[default(Vec::new())]
    pub player_priority: ConfigProperty<Vec<String>>,

    /// Format string for the label.
    ///
    /// ## Placeholders
    ///
    /// - `{{ title }}` - Track title
    /// - `{{ artist }}` - Artist name(s)
    /// - `{{ album }}` - Album name
    /// - `{{ status }}` - Playback status text (Playing, Paused, Stopped)
    /// - `{{ status_icon }}` - Playback status icon character
    ///
    /// ## Examples
    ///
    /// - `"{{ title }} - {{ artist }}"` - "Bohemian Rhapsody - Queen"
    /// - `"{{ status_icon }} {{ title }}"` - "▶ Bohemian Rhapsody"
    /// - `"{{ artist }}: {{ title }} ({{ album }})"` - "Queen: Bohemian Rhapsody (A Night at the Opera)"
    #[default(String::from("{{ title }} - {{ artist }}"))]
    pub format: ConfigProperty<String>,

    /// Symbolic icon name for default mode.
    #[serde(rename = "icon-name")]
    #[default(String::from("ld-music-symbolic"))]
    pub icon_name: ConfigProperty<String>,

    /// Icon shown for spinning-disc mode.
    #[serde(rename = "spinning-disc-icon")]
    #[default(String::from("ld-disc-3-symbolic"))]
    pub spinning_disc_icon: ConfigProperty<String>,

    /// Display border around button.
    #[serde(rename = "border-show")]
    #[default(false)]
    pub border_show: ConfigProperty<bool>,

    /// Border color token.
    #[serde(rename = "border-color")]
    #[default(ColorValue::Token(CssToken::Blue))]
    pub border_color: ConfigProperty<ColorValue>,

    /// Display module icon.
    #[serde(rename = "icon-show")]
    #[default(true)]
    pub icon_show: ConfigProperty<bool>,

    /// Icon foreground color. Auto selects based on variant for contrast.
    #[serde(rename = "icon-color")]
    #[default(ColorValue::Auto)]
    pub icon_color: ConfigProperty<ColorValue>,

    /// Icon container background color token.
    #[serde(rename = "icon-bg-color")]
    #[default(ColorValue::Token(CssToken::Blue))]
    pub icon_bg_color: ConfigProperty<ColorValue>,

    /// Display text label.
    #[serde(rename = "label-show")]
    #[default(true)]
    pub label_show: ConfigProperty<bool>,

    /// Label text color token.
    #[serde(rename = "label-color")]
    #[default(ColorValue::Token(CssToken::Blue))]
    pub label_color: ConfigProperty<ColorValue>,

    /// Max label characters before truncation with ellipsis. Set to 0 to disable.
    #[serde(rename = "label-max-length")]
    #[default(35)]
    pub label_max_length: ConfigProperty<u32>,

    /// Button background color token.
    #[serde(rename = "button-bg-color")]
    #[default(ColorValue::Token(CssToken::BgSurfaceElevated))]
    pub button_bg_color: ConfigProperty<ColorValue>,

    /// Action on left click.
    #[serde(rename = "left-click")]
    #[default(ClickAction::Dropdown(String::from("media")))]
    pub left_click: ConfigProperty<ClickAction>,

    /// Action on right click.
    #[serde(rename = "right-click")]
    #[default(ClickAction::None)]
    pub right_click: ConfigProperty<ClickAction>,

    /// Action on middle click.
    #[serde(rename = "middle-click")]
    #[default(ClickAction::None)]
    pub middle_click: ConfigProperty<ClickAction>,

    /// Action on scroll up.
    #[serde(rename = "scroll-up")]
    #[default(ClickAction::None)]
    pub scroll_up: ConfigProperty<ClickAction>,

    /// Action on scroll down.
    #[serde(rename = "scroll-down")]
    #[default(ClickAction::None)]
    pub scroll_down: ConfigProperty<ClickAction>,

    /// Controls when the media bar module is visible.
    #[serde(rename = "visibility-mode")]
    #[default(MediaVisibilityMode::Always)]
    pub visibility_mode: ConfigProperty<MediaVisibilityMode>,

    /// Automatically switch the active player when playback starts or the active player becomes idle.
    #[serde(rename = "auto-switch-player")]
    #[default(true)]
    pub auto_switch_player: ConfigProperty<bool>,

    /// Show a crisp square album cover thumbnail in the bar module.
    #[serde(rename = "show-cover-art")]
    #[default(false)]
    pub show_cover_art: ConfigProperty<bool>,

    /// Show inline previous / play-pause / next controls in the bar module.
    #[serde(rename = "show-controls")]
    #[default(false)]
    pub show_controls: ConfigProperty<bool>,

    /// Show a thin playback progress bar along the bottom edge of the bar module.
    #[serde(rename = "show-progress")]
    #[default(false)]
    pub show_progress: ConfigProperty<bool>,
}

/// Visibility policy for the media bar module.
#[wayle_enum(default)]
pub enum MediaVisibilityMode {
    /// Always show the module on the bar.
    #[default]
    Always,
    /// Hide when no MPRIS player is available.
    HideWhenNoPlayer,
    /// Hide when no player is available, or when stopped with no track metadata.
    HideWhenIdle,
    /// Show only while a player is actively playing.
    OnlyWhenPlaying,
}

impl MediaVisibilityMode {
    /// Returns the kebab-case string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Always => "always",
            Self::HideWhenNoPlayer => "hide-when-no-player",
            Self::HideWhenIdle => "hide-when-idle",
            Self::OnlyWhenPlaying => "only-when-playing",
        }
    }
}

/// Icon display mode for the media module.
#[wayle_enum(default)]
pub enum MediaIconType {
    /// Static icon from icon-name field.
    Default,
    /// Dynamic icon from media player's desktop entry, falling back to icon-name.
    Application,
    /// Spinning disc icon that animates during playback. Uses slightly more CPU.
    SpinningDisc,
    /// Maps player to icon via glob patterns, with built-in mappings for common players.
    #[default]
    ApplicationMapped,
}

impl MediaIconType {
    /// Returns the kebab-case string representation.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Application => "application",
            Self::SpinningDisc => "spinning-disc",
            Self::ApplicationMapped => "application-mapped",
        }
    }
}

impl ModuleInfoProvider for MediaConfig {
    fn module_info() -> ModuleInfo {
        ModuleInfo {
            name: String::from("media"),
            schema: || schema_for!(MediaConfig),
            layout_id: Some(String::from("media")),
            array_entry: false,
        }
    }

    fn groups() -> Vec<ConfigGroup> {
        GroupDefaults::bar_button()
    }
}

crate::register_module!(MediaConfig);
