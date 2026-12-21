use std::rc::Rc;

use relm4::prelude::*;
use wayle_widgets::prelude::BarSettings;

use super::{StatusHubInit, StatusHubModule};
use crate::shell::{
    bar::{
        dropdowns::DropdownRegistry,
        modules::registry::{ModuleFactory, ModuleInstance, dynamic_controller},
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
        let init = StatusHubInit {
            is_vertical: settings.is_vertical.clone(),
            audio: services.audio.clone(),
            battery: services.battery.clone(),
            bluetooth: services.bluetooth.clone(),
            network: services.network.clone(),
            notification: services.notification.clone(),
            config: services.config.clone(),
            dropdowns: Rc::clone(dropdowns),
        };
        let controller = dynamic_controller(StatusHubModule::builder().launch(init).detach());
        Some(ModuleInstance { controller, class })
    }
}
