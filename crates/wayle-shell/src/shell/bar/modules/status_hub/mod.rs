mod factory;
mod helpers;
mod styling;
mod watchers;

use std::{rc::Rc, sync::Arc};

use gtk4::{
    glib::Propagation,
    prelude::{BoxExt, ButtonExt, GestureExt, OrientableExt, WidgetExt},
};
use relm4::{ComponentParts, ComponentSender, gtk, prelude::*};
use tracing::warn;
use wayle_audio::{AudioService, volume::types::Volume};
use wayle_battery::{BatteryService, types::DeviceState};
use wayle_bluetooth::BluetoothService;
use wayle_config::{ClickAction, ConfigProperty, ConfigService};
use wayle_core::DeferredService;
use wayle_network::{NetworkService, types::states::NetworkStatus};
use wayle_notification::NotificationService;
use wayle_widgets::{
    WatcherToken,
    prelude::{
        BarContainer, BarContainerBehavior, BarContainerColors, BarContainerInit,
        force_window_resize,
    },
};

pub(crate) use self::factory::Factory;
use self::helpers::{
    HubPolicy, HubSnapshot, NetworkSnapshot, SlotView, compute_hub_view,
};
use crate::shell::bar::dropdowns::{self, DropdownRegistry};

const TONE_CLASSES: [&str; 4] = ["tone-danger", "tone-good", "tone-info", "tone-warn"];

pub(crate) struct StatusHubInit {
    pub is_vertical: ConfigProperty<bool>,
    pub audio: Option<Arc<AudioService>>,
    pub battery: Option<Arc<BatteryService>>,
    pub bluetooth: DeferredService<BluetoothService>,
    pub network: Option<Arc<NetworkService>>,
    pub notification: Option<Arc<NotificationService>>,
    pub config: Arc<ConfigService>,
    pub dropdowns: Rc<DropdownRegistry>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SlotKind {
    Network,
    Microphone,
    Bluetooth,
    Battery,
    Volume,
    Notifications,
}

#[derive(Debug)]
pub(crate) enum StatusHubMsg {
    Click(SlotKind),
    ScrollVolume { up: bool },
    ToggleOutputMute,
    ToggleInputMute,
    ToggleDnd,
}

#[derive(Debug)]
pub(crate) enum StatusHubCmd {
    Refresh,
    AudioDevicesChanged,
    NetworkDevicesChanged,
    BluetoothReady(Arc<BluetoothService>),
    StylingChanged,
    OrientationChanged(bool),
}

struct SlotWidget {
    button: gtk::Button,
    icon: gtk::Image,
    label: gtk::Label,
    dot: Option<gtk::Box>,
    in_conditional: bool,
}

impl SlotWidget {
    fn new(kind: SlotKind, with_dot: bool, sender: &ComponentSender<StatusHubModule>) -> Self {
        let icon = gtk::Image::new();
        icon.set_valign(gtk::Align::Center);
        icon.set_halign(gtk::Align::Center);

        let label = gtk::Label::new(None);
        label.add_css_class("status-hub-label");
        label.set_valign(gtk::Align::Center);
        label.set_visible(false);

        let content = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        content.add_css_class("status-hub-slot-content");
        content.set_valign(gtk::Align::Center);
        content.append(&icon);
        content.append(&label);

        let button = gtk::Button::builder()
            .css_classes(["status-hub-slot"])
            .visible(false)
            .build();
        button.set_cursor_from_name(Some("pointer"));

        let dot = if with_dot {
            let overlay = gtk::Overlay::new();
            overlay.set_child(Some(&content));
            let dot = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            dot.add_css_class("status-hub-mic-dot");
            dot.set_halign(gtk::Align::End);
            dot.set_valign(gtk::Align::Start);
            dot.set_visible(false);
            overlay.add_overlay(&dot);
            button.set_child(Some(&overlay));
            Some(dot)
        } else {
            button.set_child(Some(&content));
            None
        };

        button.connect_clicked({
            let sender = sender.clone();
            move |_| {
                sender.input(StatusHubMsg::Click(kind));
            }
        });

        match kind {
            SlotKind::Volume => {
                let scroll =
                    gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
                let scroll_sender = sender.clone();
                scroll.connect_scroll(move |_, _, dy| {
                    if dy.abs() > f64::EPSILON {
                        scroll_sender.input(StatusHubMsg::ScrollVolume { up: dy < 0.0 });
                    }
                    Propagation::Stop
                });
                button.add_controller(scroll);

                let middle = gtk::GestureClick::builder().button(2).build();
                let middle_sender = sender.clone();
                middle.connect_released(move |gesture, _, _, _| {
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                    middle_sender.input(StatusHubMsg::ToggleOutputMute);
                });
                button.add_controller(middle);
            }
            SlotKind::Microphone => {
                let middle = gtk::GestureClick::builder().button(2).build();
                let middle_sender = sender.clone();
                middle.connect_released(move |gesture, _, _, _| {
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                    middle_sender.input(StatusHubMsg::ToggleInputMute);
                });
                button.add_controller(middle);
            }
            SlotKind::Notifications => {
                let middle = gtk::GestureClick::builder().button(2).build();
                let middle_sender = sender.clone();
                middle.connect_released(move |gesture, _, _, _| {
                    gesture.set_state(gtk::EventSequenceState::Claimed);
                    middle_sender.input(StatusHubMsg::ToggleDnd);
                });
                button.add_controller(middle);
            }
            _ => {}
        }

        Self {
            button,
            icon,
            label,
            dot,
            in_conditional: false,
        }
    }

    fn apply(&mut self, view: &SlotView, conditional_box: &gtk::Box, pinned_box: &gtk::Box) {
        self.button.set_visible(view.visible);
        if !view.visible {
            return;
        }

        if view.conditional != self.in_conditional {
            if self.in_conditional {
                conditional_box.remove(&self.button);
                pinned_box.append(&self.button);
            } else {
                pinned_box.remove(&self.button);
                conditional_box.append(&self.button);
            }
            self.in_conditional = view.conditional;
        }

        self.icon.set_icon_name(Some(view.icon));
        match view.label.as_deref() {
            Some(text) if !text.is_empty() => {
                self.label.set_text(text);
                self.label.set_visible(true);
            }
            _ => {
                self.label.set_visible(false);
            }
        }
        self.button.set_tooltip_text(Some(&view.tooltip));

        for class in TONE_CLASSES {
            self.button.remove_css_class(class);
        }
        if let Some(class) = view.tone.css_class() {
            self.button.add_css_class(class);
        }

        if view.pulse {
            self.button.add_css_class("is-pulsing");
        } else {
            self.button.remove_css_class("is-pulsing");
        }

        if let Some(dot) = self.dot.as_ref() {
            dot.set_visible(view.dot);
        }
    }
}

pub(crate) struct StatusHubModule {
    container: Controller<BarContainer>,
    conditional_box: gtk::Box,
    divider: gtk::Separator,
    pinned_box: gtk::Box,
    network_slot: SlotWidget,
    mic_slot: SlotWidget,
    bt_slot: SlotWidget,
    battery_slot: SlotWidget,
    volume_slot: SlotWidget,
    notif_slot: SlotWidget,
    audio: Option<Arc<AudioService>>,
    battery: Option<Arc<BatteryService>>,
    bluetooth: Option<Arc<BluetoothService>>,
    network: Option<Arc<NetworkService>>,
    notification: Option<Arc<NotificationService>>,
    audio_watcher_token: WatcherToken,
    network_watcher_token: WatcherToken,
    bt_watcher_token: WatcherToken,
    css_provider: gtk::CssProvider,
    visible: ConfigProperty<bool>,
    config: Arc<ConfigService>,
    dropdowns: Rc<DropdownRegistry>,
}

#[relm4::component(pub(crate))]
impl Component for StatusHubModule {
    type Init = StatusHubInit;
    type Input = StatusHubMsg;
    type Output = ();
    type CommandOutput = StatusHubCmd;

    view! {
        gtk::Box {
            add_css_class: "status-hub",

            #[local_ref]
            container -> gtk::Box {
                #[local_ref]
                conditional_box -> gtk::Box {
                    add_css_class: "status-hub-group",
                },

                #[local_ref]
                divider -> gtk::Separator {
                    add_css_class: "status-hub-divider",
                    set_visible: false,
                },

                #[local_ref]
                pinned_box -> gtk::Box {
                    add_css_class: "status-hub-group",
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let full_config = init.config.config();
        let cfg = &full_config.modules.status_hub;
        let styling_config = &full_config.styling;
        let bar_config = &full_config.bar;

        let visible = ConfigProperty::new(true);

        let container = BarContainer::builder()
            .launch(BarContainerInit {
                colors: BarContainerColors {
                    background: cfg.button_bg_color.clone(),
                    border_color: cfg.border_color.clone(),
                },
                behavior: BarContainerBehavior {
                    show_border: cfg.border_show.clone(),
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

        let conditional_box = gtk::Box::new(orientation, 0);
        let pinned_box = gtk::Box::new(orientation, 0);
        let divider_orientation = if init.is_vertical.get() {
            gtk::Orientation::Horizontal
        } else {
            gtk::Orientation::Vertical
        };
        let divider = gtk::Separator::new(divider_orientation);
        divider.set_valign(gtk::Align::Center);

        let network_slot = SlotWidget::new(SlotKind::Network, false, &sender);
        let mic_slot = SlotWidget::new(SlotKind::Microphone, true, &sender);
        let bt_slot = SlotWidget::new(SlotKind::Bluetooth, false, &sender);
        let battery_slot = SlotWidget::new(SlotKind::Battery, false, &sender);
        let volume_slot = SlotWidget::new(SlotKind::Volume, false, &sender);
        let notif_slot = SlotWidget::new(SlotKind::Notifications, false, &sender);

        // Initial placement matches pinned order: network, mic, bt, battery, volume, notifications.
        for slot in [
            &network_slot,
            &mic_slot,
            &bt_slot,
            &battery_slot,
            &volume_slot,
            &notif_slot,
        ] {
            pinned_box.append(&slot.button);
        }

        let css_provider = styling::init_css_provider(&root, &init.config);

        let bt_initial = init.bluetooth.get();
        watchers::spawn_watchers(
            &sender,
            &init.is_vertical,
            &watchers::WatcherServices {
                audio: init.audio.clone(),
                battery: init.battery.clone(),
                bluetooth: init.bluetooth,
                network: init.network.clone(),
                notification: init.notification.clone(),
            },
            &init.config,
        );

        let mut model = Self {
            container,
            conditional_box,
            divider,
            pinned_box,
            network_slot,
            mic_slot,
            bt_slot,
            battery_slot,
            volume_slot,
            notif_slot,
            audio: init.audio,
            battery: init.battery,
            bluetooth: bt_initial,
            network: init.network,
            notification: init.notification,
            audio_watcher_token: WatcherToken::new(),
            network_watcher_token: WatcherToken::new(),
            bt_watcher_token: WatcherToken::new(),
            css_provider,
            visible,
            config: init.config,
            dropdowns: init.dropdowns,
        };

        if let Some(audio) = model.audio.clone() {
            watchers::spawn_audio_device_watchers(&sender, &audio, &mut model.audio_watcher_token);
        }
        if let Some(network) = model.network.clone() {
            watchers::spawn_network_device_watchers(
                &sender,
                &network,
                &mut model.network_watcher_token,
            );
        }
        if let Some(bt) = model.bluetooth.clone() {
            watchers::spawn_bluetooth_watchers(&sender, &bt, &mut model.bt_watcher_token);
        }

        model.refresh();

        let container = model.container.widget();
        let conditional_box = &model.conditional_box;
        let divider = &model.divider;
        let pinned_box = &model.pinned_box;
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, _sender: ComponentSender<Self>, _root: &Self::Root) {
        match msg {
            StatusHubMsg::Click(kind) => {
                let (dropdown, widget) = match kind {
                    SlotKind::Network => ("network", &self.network_slot.button),
                    SlotKind::Microphone => ("audio", &self.mic_slot.button),
                    SlotKind::Bluetooth => ("bluetooth", &self.bt_slot.button),
                    SlotKind::Battery => ("battery", &self.battery_slot.button),
                    SlotKind::Volume => ("audio", &self.volume_slot.button),
                    SlotKind::Notifications => ("notification", &self.notif_slot.button),
                };
                let action = ClickAction::Dropdown(String::from(dropdown));
                dropdowns::dispatch_click_widget(&action, &self.dropdowns, widget);
            }
            StatusHubMsg::ScrollVolume { up } => {
                let Some(device) = self
                    .audio
                    .as_ref()
                    .and_then(|audio| audio.default_output.get())
                else {
                    return;
                };
                let current = device.volume.get();
                let next_pct = if up {
                    (current.average_percentage().round() + 5.0).clamp(0.0, 100.0)
                } else {
                    (current.average_percentage().round() - 5.0).clamp(0.0, 100.0)
                };
                let next = Volume::from_percentage(next_pct, current.channels());
                tokio::spawn(async move {
                    if let Err(error) = device.set_volume(next).await {
                        warn!(error = %error, "status-hub set_volume failed");
                    }
                });
            }
            StatusHubMsg::ToggleOutputMute => {
                let Some(device) = self
                    .audio
                    .as_ref()
                    .and_then(|audio| audio.default_output.get())
                else {
                    return;
                };
                let next = !device.muted.get();
                tokio::spawn(async move {
                    if let Err(error) = device.set_mute(next).await {
                        warn!(error = %error, "status-hub output set_mute failed");
                    }
                });
            }
            StatusHubMsg::ToggleInputMute => {
                let Some(device) = self
                    .audio
                    .as_ref()
                    .and_then(|audio| audio.default_input.get())
                else {
                    return;
                };
                let next = !device.muted.get();
                tokio::spawn(async move {
                    if let Err(error) = device.set_mute(next).await {
                        warn!(error = %error, "status-hub input set_mute failed");
                    }
                });
            }
            StatusHubMsg::ToggleDnd => {
                if let Some(notification) = self.notification.as_ref() {
                    notification.set_dnd(!notification.dnd.get());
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
            StatusHubCmd::Refresh => {
                self.refresh();
                if let Some(parent) = root.parent() {
                    parent.set_visible(self.visible.get());
                }
                force_window_resize(root);
            }
            StatusHubCmd::AudioDevicesChanged => {
                if let Some(audio) = self.audio.clone() {
                    watchers::spawn_audio_device_watchers(
                        &sender,
                        &audio,
                        &mut self.audio_watcher_token,
                    );
                }
                self.refresh();
                force_window_resize(root);
            }
            StatusHubCmd::NetworkDevicesChanged => {
                if let Some(network) = self.network.clone() {
                    watchers::spawn_network_device_watchers(
                        &sender,
                        &network,
                        &mut self.network_watcher_token,
                    );
                }
                self.refresh();
                force_window_resize(root);
            }
            StatusHubCmd::BluetoothReady(bt) => {
                watchers::spawn_bluetooth_watchers(&sender, &bt, &mut self.bt_watcher_token);
                self.bluetooth = Some(bt);
                self.refresh();
                force_window_resize(root);
            }
            StatusHubCmd::StylingChanged => {
                styling::reload_css(&self.css_provider, &self.config);
                force_window_resize(root);
            }
            StatusHubCmd::OrientationChanged(vertical) => {
                let orientation = if vertical {
                    gtk::Orientation::Vertical
                } else {
                    gtk::Orientation::Horizontal
                };
                self.conditional_box.set_orientation(orientation);
                self.pinned_box.set_orientation(orientation);
                self.divider.set_orientation(if vertical {
                    gtk::Orientation::Horizontal
                } else {
                    gtk::Orientation::Vertical
                });
                force_window_resize(root);
            }
        }
    }
}

impl StatusHubModule {
    fn refresh(&mut self) {
        let snap = self.snapshot();
        let cfg = &self.config.config().modules.status_hub;
        let policy = HubPolicy {
            network: cfg.network.get(),
            microphone: cfg.microphone.get(),
            bluetooth: cfg.bluetooth.get(),
            battery: cfg.battery.get(),
            volume: cfg.volume.get(),
            notifications: cfg.notifications.get(),
            show_labels: cfg.show_labels.get(),
            group_divider: cfg.group_divider.get(),
        };

        let view = compute_hub_view(&snap, policy);
        self.network_slot
            .apply(&view.network, &self.conditional_box, &self.pinned_box);
        self.mic_slot
            .apply(&view.microphone, &self.conditional_box, &self.pinned_box);
        self.bt_slot
            .apply(&view.bluetooth, &self.conditional_box, &self.pinned_box);
        self.battery_slot
            .apply(&view.battery, &self.conditional_box, &self.pinned_box);
        self.volume_slot
            .apply(&view.volume, &self.conditional_box, &self.pinned_box);
        self.notif_slot
            .apply(&view.notifications, &self.conditional_box, &self.pinned_box);

        self.conditional_box.set_visible(
            [
                &view.network,
                &view.microphone,
                &view.bluetooth,
                &view.battery,
                &view.volume,
                &view.notifications,
            ]
            .iter()
            .any(|s| s.visible && s.conditional),
        );
        self.pinned_box.set_visible(
            [
                &view.network,
                &view.microphone,
                &view.bluetooth,
                &view.battery,
                &view.volume,
                &view.notifications,
            ]
            .iter()
            .any(|s| s.visible && !s.conditional),
        );
        self.divider.set_visible(view.show_divider);
        self.visible.set(view.any_visible);
    }

    fn snapshot(&self) -> HubSnapshot {
        let network = self.network.as_ref().map_or_else(
            NetworkSnapshot::default,
            |svc| {
                let wifi = svc.wifi.get();
                let wired = svc.wired.get();
                NetworkSnapshot {
                    wifi_available: wifi.is_some(),
                    wifi_enabled: wifi.as_ref().is_some_and(|w| w.enabled.get()),
                    wifi_status: wifi
                        .as_ref()
                        .map_or(NetworkStatus::Disconnected, |w| w.connectivity.get()),
                    wifi_ssid: wifi.as_ref().and_then(|w| w.ssid.get()),
                    wired_available: wired.is_some(),
                    wired_status: wired
                        .as_ref()
                        .map_or(NetworkStatus::Disconnected, |e| e.connectivity.get()),
                }
            },
        );

        let (mic_available, mic_active, mic_muted, mic_app_label) = self.audio.as_ref().map_or(
            (false, false, false, None),
            |audio| {
                let input = audio.default_input.get();
                let streams = audio.recording_streams.get();
                let active_stream = streams.iter().find(|s| !s.corked.get());
                let app_label = active_stream.and_then(|s| {
                    s.application_name
                        .get()
                        .filter(|name| !name.is_empty())
                        .or_else(|| {
                            let n = s.name.get();
                            (!n.is_empty()).then_some(n)
                        })
                });
                (
                    input.is_some() || !streams.is_empty(),
                    active_stream.is_some(),
                    input.as_ref().is_some_and(|d| d.muted.get()),
                    app_label,
                )
            },
        );

        let (volume_available, volume_percent, volume_muted) = self
            .audio
            .as_ref()
            .and_then(|audio| audio.default_output.get())
            .map_or((false, 0, false), |output| {
                (
                    true,
                    output.volume.get().average_percentage().round() as u16,
                    output.muted.get(),
                )
            });

        let (bt_available, bt_enabled, bt_connected_count, bt_connected_label) =
            self.bluetooth.as_ref().map_or(
                (false, false, 0, None),
                |bt| {
                    let connected_ids = bt.connected.get();
                    let label = bt
                        .devices
                        .get()
                        .into_iter()
                        .find(|d| connected_ids.iter().any(|addr| addr == &d.address.get()))
                        .map(|d| d.alias.get());
                    (
                        bt.available.get(),
                        bt.enabled.get(),
                        connected_ids.len(),
                        label,
                    )
                },
            );

        let (battery_present, battery_percent, battery_state) = self
            .battery
            .as_ref()
            .map_or((false, 0.0, DeviceState::Unknown), |svc| {
                (
                    svc.device.is_present.get(),
                    svc.device.percentage.get(),
                    svc.device.state.get(),
                )
            });

        let (notif_available, notif_count, notif_dnd) = self
            .notification
            .as_ref()
            .map_or((false, 0, false), |svc| {
                (true, svc.notifications.get().len(), svc.dnd.get())
            });

        HubSnapshot {
            network,
            network_service_present: self.network.is_some(),
            mic_available,
            mic_active,
            mic_muted,
            mic_app_label,
            bt_available,
            bt_enabled,
            bt_connected_count,
            bt_connected_label,
            battery_present,
            battery_percent,
            battery_state,
            volume_available,
            volume_percent,
            volume_muted,
            notif_available,
            notif_count,
            notif_dnd,
        }
    }
}
