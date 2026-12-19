//! Umbriel workspace switcher bar module.

mod button;
mod factory;
mod helpers;
mod messages;
mod methods;
mod styling;
mod watchers;

use std::{rc::Rc, sync::Arc, time::Duration};

use gtk::prelude::*;
use relm4::{factory::FactoryVecDeque, prelude::*};
use tokio_util::sync::CancellationToken;
use wayle_config::ConfigService;
use wayle_widgets::{prelude::BarSettings, utils::force_window_resize};

use self::button::{UmbrielWorkspaceButton, UmbrielWorkspaceButtonOutput};
pub(crate) use self::{
    factory::Factory,
    messages::{UmbrielWorkspacesCmd, UmbrielWorkspacesInit, UmbrielWorkspacesMsg},
};
use crate::{
    services::UmbrielService,
    shell::{bar::dropdowns::DropdownRegistry, helpers::COMPONENT_CSS_PRIORITY},
};

pub(super) const BLINK_INTERVAL: Duration = Duration::from_millis(500);

pub(crate) struct UmbrielWorkspaces {
    pub(super) umbriel: Arc<UmbrielService>,
    pub(super) config: Arc<ConfigService>,
    pub(super) settings: BarSettings,
    pub(super) dropdowns: Rc<DropdownRegistry>,
    pub(super) css_provider: gtk::CssProvider,
    pub(super) buttons: FactoryVecDeque<UmbrielWorkspaceButton>,
    pub(super) blink_on: bool,
    pub(super) blink_token: Option<CancellationToken>,
    pub(super) urgent_present: bool,
}

#[relm4::component(pub(crate))]
impl Component for UmbrielWorkspaces {
    type Init = UmbrielWorkspacesInit;
    type Input = UmbrielWorkspacesMsg;
    type Output = ();
    type CommandOutput = UmbrielWorkspacesCmd;

    view! {
        gtk::Box {
            add_css_class: "workspaces",
            add_css_class: "umbriel",
            #[watch]
            set_orientation: model.orientation(),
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
        let workspaces_config = &config.modules.umbriel_workspaces;
        let theme_provider = config.styling.theme_provider.clone();
        let bar_scale = config.bar.scale.clone();

        watchers::spawn_watchers(
            &sender,
            workspaces_config,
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
                UmbrielWorkspaceButtonOutput::LeftClick(id) => UmbrielWorkspacesMsg::LeftClick(id),
                UmbrielWorkspaceButtonOutput::MiddleClick(id) => {
                    UmbrielWorkspacesMsg::MiddleClick(id)
                }
                UmbrielWorkspaceButtonOutput::RightClick(id) => {
                    UmbrielWorkspacesMsg::RightClick(id)
                }
                UmbrielWorkspaceButtonOutput::ScrollUp => UmbrielWorkspacesMsg::ScrollUp,
                UmbrielWorkspaceButtonOutput::ScrollDown => UmbrielWorkspacesMsg::ScrollDown,
            },
        );

        let mut model = Self {
            umbriel: init.umbriel,
            config: init.config,
            settings: init.settings,
            dropdowns: init.dropdowns,
            css_provider,
            buttons,
            blink_on: false,
            blink_token: None,
            urgent_present: false,
        };
        styling::apply_styling(&model.css_provider, &model.config, &model.settings);
        model.rebuild_buttons();
        model.sync_blink(&sender);

        let widgets = view_output!();
        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        let ws_config = &self.config.config().modules.umbriel_workspaces;

        match msg {
            UmbrielWorkspacesMsg::LeftClick(id) => {
                self.dispatch_click_action(ws_config.left_click.get(), &id);
            }
            UmbrielWorkspacesMsg::MiddleClick(id) => {
                self.dispatch_click_action(ws_config.middle_click.get(), &id);
            }
            UmbrielWorkspacesMsg::RightClick(id) => {
                self.dispatch_click_action(ws_config.right_click.get(), &id);
            }
            UmbrielWorkspacesMsg::ScrollUp => {
                self.dispatch_scroll_action(ws_config.scroll_up.get());
            }
            UmbrielWorkspacesMsg::ScrollDown => {
                self.dispatch_scroll_action(ws_config.scroll_down.get());
            }
        }
    }

    fn update_cmd(
        &mut self,
        msg: UmbrielWorkspacesCmd,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match msg {
            UmbrielWorkspacesCmd::WorkspacesChanged => {
                self.rebuild_buttons();
                self.sync_blink(&sender);
                force_window_resize(root);
            }
            UmbrielWorkspacesCmd::ConfigChanged => {
                styling::apply_styling(&self.css_provider, &self.config, &self.settings);
                self.rebuild_buttons();
                self.sync_blink(&sender);
                force_window_resize(root);
            }
            UmbrielWorkspacesCmd::BlinkTick => {
                self.blink_on = !self.blink_on;
                self.rebuild_buttons();
            }
        }
    }
}

impl Drop for UmbrielWorkspaces {
    fn drop(&mut self) {
        gtk::style_context_remove_provider_for_display(
            &self.buttons.widget().display(),
            &self.css_provider,
        );
    }
}
