//! Umbriel window taskbar bar module.

mod button;
mod factory;
mod helpers;
mod messages;
mod methods;
mod styling;
mod watchers;

use std::{collections::HashMap, sync::Arc};

use gtk::{gio, prelude::*};
use relm4::{factory::FactoryVecDeque, prelude::*};
use wayle_config::ConfigService;
use wayle_widgets::{prelude::BarSettings, utils::force_window_resize};

use self::button::{UmbrielTaskbarButton, UmbrielTaskbarButtonOutput};
pub(crate) use self::{
    factory::Factory,
    messages::{UmbrielTaskbarCmd, UmbrielTaskbarInit, UmbrielTaskbarMsg},
};
use crate::{services::UmbrielService, shell::helpers::COMPONENT_CSS_PRIORITY};

pub(crate) struct UmbrielTaskbar {
    pub(super) umbriel: Arc<UmbrielService>,
    pub(super) config: Arc<ConfigService>,
    pub(super) settings: BarSettings,
    pub(super) css_provider: gtk::CssProvider,
    pub(super) buttons: FactoryVecDeque<UmbrielTaskbarButton>,
    pub(super) has_windows: bool,
    pub(super) icon_cache: HashMap<String, Option<gio::Icon>>,
}

#[relm4::component(pub(crate))]
impl Component for UmbrielTaskbar {
    type Init = UmbrielTaskbarInit;
    type Input = UmbrielTaskbarMsg;
    type Output = ();
    type CommandOutput = UmbrielTaskbarCmd;

    view! {
        gtk::Box {
            add_css_class: "umbriel-taskbar",
            #[watch]
            set_visible: model.has_windows,
            #[watch]
            set_orientation: model.orientation(),
            #[watch]
            set_spacing: model.item_gap_px(),
            #[watch]
            set_hexpand: model.is_vertical(),
            #[watch]
            set_vexpand: !model.is_vertical(),
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let config = init.config.config();
        let taskbar_config = &config.modules.umbriel_taskbar;
        let theme_provider = config.styling.theme_provider.clone();
        let bar_scale = config.bar.scale.clone();

        watchers::spawn_watchers(
            &sender,
            taskbar_config,
            init.umbriel.clone(),
            theme_provider,
            bar_scale,
            &init.settings,
        );

        let css_provider = gtk::CssProvider::new();
        gtk::style_context_add_provider_for_display(
            &root.display(),
            &css_provider,
            COMPONENT_CSS_PRIORITY,
        );

        let buttons = FactoryVecDeque::builder().launch(root.clone()).forward(
            sender.input_sender(),
            |output| match output {
                UmbrielTaskbarButtonOutput::LeftClick(id) => UmbrielTaskbarMsg::FocusWindow(id),
                UmbrielTaskbarButtonOutput::MiddleClick(id) => UmbrielTaskbarMsg::CloseWindow(id),
            },
        );

        let mut model = Self {
            umbriel: init.umbriel,
            config: init.config,
            settings: init.settings,
            css_provider,
            buttons,
            has_windows: false,
            icon_cache: HashMap::new(),
        };
        styling::apply_styling(&model.css_provider, &model.config, &model.settings);
        model.rebuild_buttons();

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match msg {
            UmbrielTaskbarMsg::FocusWindow(id) => {
                self.focus_window(id);
            }
            UmbrielTaskbarMsg::CloseWindow(id) => {
                if self
                    .config
                    .config()
                    .modules
                    .umbriel_taskbar
                    .middle_click_close
                    .get()
                {
                    self.close_window(id);
                }
            }
        }
    }

    fn update_cmd(
        &mut self,
        msg: UmbrielTaskbarCmd,
        _sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match msg {
            UmbrielTaskbarCmd::StateChanged => {
                self.rebuild_buttons();
                force_window_resize(root);
            }
            UmbrielTaskbarCmd::ConfigChanged => {
                self.icon_cache.clear();
                styling::apply_styling(&self.css_provider, &self.config, &self.settings);
                self.rebuild_buttons();
                force_window_resize(root);
            }
        }
    }
}

impl Drop for UmbrielTaskbar {
    fn drop(&mut self) {
        gtk::style_context_remove_provider_for_display(
            &self.buttons.widget().display(),
            &self.css_provider,
        );
    }
}
