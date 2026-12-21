//! Factory entry: gate on Umbriel compositor + service availability,
//! then launch the [`UmbrielTaskbar`] component.

use std::rc::Rc;

use relm4::prelude::*;
use wayle_widgets::prelude::BarSettings;

use super::{UmbrielTaskbar, UmbrielTaskbarInit};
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
        _dropdowns: &Rc<DropdownRegistry>,
        class: Option<String>,
    ) -> Option<ModuleInstance> {
        if !require_umbriel("umbriel-taskbar") {
            return None;
        }
        let umbriel = services.umbriel.clone()?;

        let init = UmbrielTaskbarInit {
            settings: settings.clone(),
            umbriel,
            config: services.config.clone(),
        };
        let controller = dynamic_controller(UmbrielTaskbar::builder().launch(init).detach());
        Some(ModuleInstance { controller, class })
    }
}
