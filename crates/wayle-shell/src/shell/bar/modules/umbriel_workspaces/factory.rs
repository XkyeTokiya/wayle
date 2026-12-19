//! Factory entry: gate on Umbriel compositor + service availability,
//! then launch the [`UmbrielWorkspaces`] component.

use std::rc::Rc;

use relm4::prelude::*;
use wayle_widgets::prelude::BarSettings;

use super::{UmbrielWorkspaces, UmbrielWorkspacesInit};
use crate::shell::{
    bar::{
        dropdowns::DropdownRegistry,
        modules::registry::{ModuleFactory, ModuleInstance, dynamic_controller, require_umbriel},
    },
    services::ShellServices,
};

pub(crate) struct Factory;

impl ModuleFactory for Factory {
    fn create(
        settings: &BarSettings,
        services: &ShellServices,
        dropdowns: &Rc<DropdownRegistry>,
        class: Option<String>,
    ) -> Option<ModuleInstance> {
        if !require_umbriel("umbriel-workspaces") {
            return None;
        }
        let umbriel = services.umbriel.clone()?;

        let init = UmbrielWorkspacesInit {
            settings: settings.clone(),
            umbriel,
            config: services.config.clone(),
            dropdowns: dropdowns.clone(),
        };
        let controller = dynamic_controller(UmbrielWorkspaces::builder().launch(init).detach());
        Some(ModuleInstance { controller, class })
    }
}
