//! Messages and init payload for [`super::UmbrielTaskbar`].

use std::sync::Arc;

use wayle_config::ConfigService;
use wayle_widgets::prelude::BarSettings;

use crate::services::UmbrielService;

pub(crate) struct UmbrielTaskbarInit {
    pub settings: BarSettings,
    pub umbriel: Arc<UmbrielService>,
    pub config: Arc<ConfigService>,
}

#[derive(Debug)]
pub(crate) enum UmbrielTaskbarMsg {
    FocusWindow(String),
    CloseWindow(String),
}

#[derive(Debug)]
pub(crate) enum UmbrielTaskbarCmd {
    StateChanged,
    ConfigChanged,
}
