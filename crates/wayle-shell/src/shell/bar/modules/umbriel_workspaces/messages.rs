//! Message types for the [`UmbrielWorkspaces`] Relm4 component.

use std::{rc::Rc, sync::Arc};

use wayle_config::ConfigService;
use wayle_widgets::prelude::BarSettings;

use crate::{services::UmbrielService, shell::bar::dropdowns::DropdownRegistry};

pub(crate) struct UmbrielWorkspacesInit {
    pub settings: BarSettings,
    pub umbriel: Arc<UmbrielService>,
    pub config: Arc<ConfigService>,
    pub dropdowns: Rc<DropdownRegistry>,
}

#[derive(Debug)]
pub(crate) enum UmbrielWorkspacesMsg {
    LeftClick(String),
    MiddleClick(String),
    RightClick(String),
    ScrollUp,
    ScrollDown,
}

#[derive(Debug)]
pub(crate) enum UmbrielWorkspacesCmd {
    WorkspacesChanged,
    ConfigChanged,
    BlinkTick,
}
