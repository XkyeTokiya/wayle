mod factory;
mod helpers;
mod item;
mod messages;
mod methods;
mod styling;
mod watchers;

use std::sync::Arc;

use gtk4::prelude::{BoxExt, ButtonExt, OrientableExt, PopoverExt, WidgetExt};
use item::SystrayItem;
use relm4::{ComponentParts, ComponentSender, factory::FactoryVecDeque, gtk, prelude::*};
use wayle_config::{ConfigProperty, ConfigService};
use wayle_widgets::prelude::{
    BarContainer, BarContainerBehavior, BarContainerColors, BarContainerInit, force_window_resize,
};

pub(crate) use self::{
    factory::Factory,
    messages::{SystrayCmd, SystrayInit, SystrayMsg},
};

pub(crate) struct SystrayModule {
    root_box: gtk::Box,
    container: Controller<BarContainer>,
    toggle_button: gtk::Button,
    toggle_icon: gtk::Image,
    items: FactoryVecDeque<SystrayItem>,
    overflow_popover: gtk::Popover,
    overflow_panel: gtk::Box,
    overflow_rows_box: gtk::Box,
    overflow_rows: Vec<(gtk::Box, FactoryVecDeque<SystrayItem>)>,
    pin_mode_button: gtk::Button,
    pin_edit_mode: ConfigProperty<bool>,
    overflow_menu_open_count: usize,
    pending_items: Option<Vec<Arc<wayle_systray::core::item::TrayItem>>>,
    css_provider: gtk::CssProvider,
    visible: ConfigProperty<bool>,
    config: Arc<ConfigService>,
}

#[relm4::component(pub(crate))]
impl Component for SystrayModule {
    type Init = SystrayInit;
    type Input = SystrayMsg;
    type Output = ();
    type CommandOutput = SystrayCmd;

    view! {
        gtk::Box {
            add_css_class: "systray",

            #[local_ref]
            container -> gtk::Box {
                #[local_ref]
                toggle_button -> gtk::Button {},

                #[local_ref]
                items_box -> gtk::Box {},
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let full_config = init.config.config();
        let config = &full_config.modules.systray;
        let styling_config = &full_config.styling;
        let bar_config = &full_config.bar;

        let visible = ConfigProperty::new(false);
        let pin_edit_mode = ConfigProperty::new(false);

        let container = BarContainer::builder()
            .launch(BarContainerInit {
                colors: BarContainerColors {
                    background: config.button_bg_color.clone(),
                    border_color: config.border_color.clone(),
                },
                behavior: BarContainerBehavior {
                    show_border: config.border_show.clone(),
                    visible: visible.clone(),
                },
                is_vertical: init.is_vertical.clone(),
                theme_provider: styling_config.theme_provider.clone(),
                border_width: bar_config.button_border_width.clone(),
                border_location: bar_config.button_border_location.clone(),
            })
            .detach();

        let orientation = if init.is_vertical.get() {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        };

        let toggle_icon = gtk::Image::from_icon_name("ld-chevron-up-symbolic");
        toggle_icon.set_valign(gtk::Align::Center);
        toggle_icon.set_halign(gtk::Align::Center);
        let toggle_button = gtk::Button::builder()
            .css_classes(["systray-overflow-toggle"])
            .tooltip_text("显示隐藏的托盘图标")
            .valign(gtk::Align::Center)
            .visible(false)
            .child(&toggle_icon)
            .build();
        toggle_button.set_cursor_from_name(Some("pointer"));
        toggle_button.connect_clicked({
            let sender = sender.clone();
            move |_| {
                sender.input(SystrayMsg::ToggleOverflow);
            }
        });

        let items = FactoryVecDeque::builder()
            .launch(gtk::Box::new(orientation, 0))
            .forward(sender.input_sender(), methods::map_item_output);

        let overflow_rows_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        overflow_rows_box.add_css_class("systray-overflow-rows");

        let pin_mode_button = gtk::Button::builder()
            .css_classes(["systray-pin-mode-toggle"])
            .tooltip_text("切换固定编辑模式（点击图标固定或收起）")
            .label("固定管理")
            .build();
        pin_mode_button.set_cursor_from_name(Some("pointer"));
        pin_mode_button.connect_clicked({
            let sender = sender.clone();
            move |_| {
                sender.input(SystrayMsg::TogglePinEditMode);
            }
        });

        let overflow_footer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        overflow_footer.add_css_class("systray-overflow-footer");
        overflow_footer.set_halign(gtk::Align::End);
        overflow_footer.append(&pin_mode_button);

        let overflow_panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
        overflow_panel.set_css_classes(&["dropdown", "systray-overflow-panel"]);
        overflow_panel.append(&overflow_rows_box);
        overflow_panel.append(&overflow_footer);

        let overflow_popover = gtk::Popover::builder()
            .css_classes(["dropdown", "systray-dropdown"])
            .has_arrow(false)
            .autohide(bar_config.dropdown_autohide.get())
            .cascade_popdown(false)
            .child(&overflow_panel)
            .build();
        overflow_popover.set_parent(&toggle_button);
        overflow_popover.connect_closed({
            let sender = sender.clone();
            move |_| {
                sender.input(SystrayMsg::OverflowClosed);
            }
        });

        let css_provider = styling::init_css_provider(items.widget(), &init.config);
        styling::attach_css_provider(&toggle_button, &css_provider);
        styling::attach_css_provider(&overflow_panel, &css_provider);

        watchers::spawn_watchers(&sender, &init.is_vertical, &init.systray, &init.config);

        let model = Self {
            root_box: root.clone(),
            container,
            toggle_button,
            toggle_icon,
            items,
            overflow_popover,
            overflow_panel,
            overflow_rows_box,
            overflow_rows: Vec::new(),
            pin_mode_button,
            pin_edit_mode,
            overflow_menu_open_count: 0,
            pending_items: None,
            css_provider,
            visible,
            config: init.config,
        };
        let container = model.container.widget();
        let toggle_button = &model.toggle_button;
        let items_box = model.items.widget();
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>, root: &Self::Root) {
        match msg {
            SystrayMsg::ToggleOverflow => {
                self.toggle_overflow_popover();
            }
            SystrayMsg::OverflowClosed => {
                self.handle_overflow_closed(&sender, root);
            }
            SystrayMsg::TogglePinEditMode => {
                let next = !self.pin_edit_mode.get();
                self.set_pin_edit_mode(next);
            }
            SystrayMsg::OverflowMenuOpenChanged(open) => {
                self.handle_overflow_menu_open_changed(open, &sender, root);
            }
            SystrayMsg::TogglePin { id, title } => {
                self.toggle_pin_item(&id, &title);
            }
            SystrayMsg::OverflowItemActivated => {
                if self.overflow_popover.is_visible() {
                    self.overflow_popover.popdown();
                }
            }
        }
    }

    fn update_cmd(
        &mut self,
        msg: Self::CommandOutput,
        sender: ComponentSender<Self>,
        root: &Self::Root,
    ) {
        match msg {
            SystrayCmd::ItemsChanged(items) => {
                self.update_items(items, &sender);
                if let Some(parent) = root.parent() {
                    parent.set_visible(self.visible.get());
                }
                force_window_resize(root);
            }
            SystrayCmd::StylingChanged => {
                styling::reload_css(&self.css_provider, &self.config);
                force_window_resize(root);
            }
            SystrayCmd::OrientationChanged(vertical) => {
                let orientation = if vertical {
                    gtk::Orientation::Vertical
                } else {
                    gtk::Orientation::Horizontal
                };
                self.items.widget().set_orientation(orientation);
                self.sync_toggle_direction();
                force_window_resize(root);
            }
        }
    }
}

impl Drop for SystrayModule {
    fn drop(&mut self) {
        if self.overflow_popover.parent().is_some() {
            self.overflow_popover.unparent();
        }
    }
}
