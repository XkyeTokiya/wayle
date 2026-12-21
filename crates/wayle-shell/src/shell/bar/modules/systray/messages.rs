use std::sync::Arc;

use wayle_config::{ConfigProperty, ConfigService};
use wayle_systray::{SystemTrayService, core::item::TrayItem};

pub(crate) struct SystrayInit {
    pub is_vertical: ConfigProperty<bool>,
    pub systray: Arc<SystemTrayService>,
    pub config: Arc<ConfigService>,
}

#[derive(Debug)]
pub(crate) enum SystrayMsg {
    ToggleOverflow,
    OverflowClosed,
    TogglePinEditMode,
    OverflowMenuOpenChanged(bool),
    TogglePin { id: String, title: String },
    OverflowItemActivated,
}

#[derive(Debug)]
#[allow(clippy::enum_variant_names)]
pub(crate) enum SystrayCmd {
    ItemsChanged(Vec<Arc<TrayItem>>),
    StylingChanged,
    OrientationChanged(bool),
}
