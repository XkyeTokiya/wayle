use schemars::schema_for;
use wayle_derive::{wayle_config, wayle_enum};

use crate::{
    ConfigProperty,
    docs::{ConfigGroup, GroupDefaults, ModuleInfo, ModuleInfoProvider},
    schemas::styling::{ColorValue, CssToken, ScaleFactor, Spacing},
};

/// Display policy for the network slot in `status-hub`.
#[wayle_enum(default)]
pub enum HubNetworkMode {
    /// Always show the network slot.
    Always,
    /// Show only when both wired and wireless connections are offline.
    #[default]
    WhenOffline,
    /// Never show the network slot.
    Hidden,
}

/// Display policy for the microphone slot in `status-hub`.
#[wayle_enum(default)]
pub enum HubMicrophoneMode {
    /// Always show the microphone slot.
    Always,
    /// Show only when an application is actively recording.
    #[default]
    WhenActive,
    /// Never show the microphone slot.
    Hidden,
}

/// Display policy for the bluetooth slot in `status-hub`.
#[wayle_enum(default)]
pub enum HubBluetoothMode {
    /// Always show the bluetooth slot.
    Always,
    /// Show only when at least one device is connected.
    WhenConnected,
    /// Never show the bluetooth slot.
    #[default]
    Hidden,
}

/// Display policy for the battery slot in `status-hub`.
#[wayle_enum(default)]
pub enum HubBatteryMode {
    /// Always show the battery slot.
    #[default]
    Always,
    /// Show only when battery is low (<= 20%) or charging.
    WhenLow,
    /// Never show the battery slot.
    Hidden,
}

/// Display policy for the volume slot in `status-hub`.
#[wayle_enum(default)]
pub enum HubVolumeMode {
    /// Always show the volume slot.
    #[default]
    Always,
    /// Show only when output is muted.
    WhenMuted,
    /// Never show the volume slot.
    Hidden,
}

/// Display policy for the notifications slot in `status-hub`.
#[wayle_enum(default)]
pub enum HubNotificationMode {
    /// Always show the notifications slot.
    #[default]
    Always,
    /// Show only when unread notifications exist or Do Not Disturb is active.
    WhenUnread,
    /// Never show the notifications slot.
    Hidden,
}

/// Aggregated system status hub combining battery, volume, notifications,
/// and conditional indicators for network, microphone, and bluetooth.
#[wayle_config(bar_container, i18n_prefix = "settings-modules-status-hub")]
pub struct StatusHubConfig {
    /// Display percentage/count labels next to icons.
    #[serde(rename = "show-labels")]
    #[default(true)]
    pub show_labels: ConfigProperty<bool>,

    /// Show a thin vertical divider between conditional and pinned slots.
    #[serde(rename = "group-divider")]
    #[default(false)]
    pub group_divider: ConfigProperty<bool>,

    /// Scale multiplier for slot icons.
    #[serde(rename = "icon-scale")]
    #[default(ScaleFactor::new(1.0))]
    pub icon_scale: ConfigProperty<ScaleFactor>,

    /// Gap between visible slots.
    #[serde(rename = "item-gap")]
    #[default(Spacing::new(0.2))]
    pub item_gap: ConfigProperty<Spacing>,

    /// Padding at container ends.
    #[serde(rename = "internal-padding")]
    #[default(Spacing::new(0.35))]
    pub internal_padding: ConfigProperty<Spacing>,

    /// Display policy for the network indicator.
    #[default(HubNetworkMode::WhenOffline)]
    pub network: ConfigProperty<HubNetworkMode>,

    /// Display policy for the microphone indicator.
    #[default(HubMicrophoneMode::WhenActive)]
    pub microphone: ConfigProperty<HubMicrophoneMode>,

    /// Display policy for the bluetooth indicator.
    #[default(HubBluetoothMode::Hidden)]
    pub bluetooth: ConfigProperty<HubBluetoothMode>,

    /// Display policy for the battery indicator.
    #[default(HubBatteryMode::Always)]
    pub battery: ConfigProperty<HubBatteryMode>,

    /// Display policy for the volume indicator.
    #[default(HubVolumeMode::Always)]
    pub volume: ConfigProperty<HubVolumeMode>,

    /// Display policy for the notifications indicator.
    #[default(HubNotificationMode::Always)]
    pub notifications: ConfigProperty<HubNotificationMode>,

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

impl ModuleInfoProvider for StatusHubConfig {
    fn module_info() -> ModuleInfo {
        ModuleInfo {
            name: String::from("status-hub"),
            schema: || schema_for!(StatusHubConfig),
            layout_id: Some(String::from("status-hub")),
            array_entry: false,
        }
    }

    fn groups() -> Vec<ConfigGroup> {
        GroupDefaults::standard()
    }
}

crate::register_module!(StatusHubConfig);
