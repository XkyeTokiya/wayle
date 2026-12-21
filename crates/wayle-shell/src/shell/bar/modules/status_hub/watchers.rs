use std::sync::Arc;

use relm4::ComponentSender;
use wayle_audio::AudioService;
use wayle_battery::BatteryService;
use wayle_bluetooth::BluetoothService;
use wayle_config::{ConfigProperty, ConfigService};
use wayle_core::DeferredService;
use wayle_network::NetworkService;
use wayle_notification::NotificationService;
use wayle_widgets::{WatcherToken, watch, watch_cancellable, watch_deferred};

use super::{StatusHubCmd, StatusHubModule};

pub(super) struct WatcherServices {
    pub(super) audio: Option<Arc<AudioService>>,
    pub(super) battery: Option<Arc<BatteryService>>,
    pub(super) bluetooth: DeferredService<BluetoothService>,
    pub(super) network: Option<Arc<NetworkService>>,
    pub(super) notification: Option<Arc<NotificationService>>,
}

pub(super) fn spawn_watchers(
    sender: &ComponentSender<StatusHubModule>,
    is_vertical: &ConfigProperty<bool>,
    services: &WatcherServices,
    config_service: &Arc<ConfigService>,
) {
    let full = config_service.config();
    let cfg = &full.modules.status_hub;

    let show_labels = cfg.show_labels.clone();
    let group_divider = cfg.group_divider.clone();
    let network = cfg.network.clone();
    let microphone = cfg.microphone.clone();
    let bluetooth = cfg.bluetooth.clone();
    let battery = cfg.battery.clone();
    let volume = cfg.volume.clone();
    let notifications = cfg.notifications.clone();
    watch!(
        sender,
        [
            show_labels.watch(),
            group_divider.watch(),
            network.watch(),
            microphone.watch(),
            bluetooth.watch(),
            battery.watch(),
            volume.watch(),
            notifications.watch(),
        ],
        |out| {
            let _ = out.send(StatusHubCmd::Refresh);
        }
    );

    let item_gap = cfg.item_gap.clone();
    let icon_scale = cfg.icon_scale.clone();
    let internal_padding = cfg.internal_padding.clone();
    let bar_scale = full.bar.scale.clone();
    watch!(
        sender,
        [
            item_gap.watch(),
            icon_scale.watch(),
            internal_padding.watch(),
            bar_scale.watch(),
        ],
        |out| {
            let _ = out.send(StatusHubCmd::StylingChanged);
        }
    );

    let is_vertical = is_vertical.clone();
    watch!(sender, [is_vertical.watch()], |out| {
        let _ = out.send(StatusHubCmd::OrientationChanged(is_vertical.get()));
    });

    if let Some(audio) = services.audio.as_ref() {
        let out_dev = audio.default_output.clone();
        let in_dev = audio.default_input.clone();
        let rec_streams = audio.recording_streams.clone();
        watch!(
            sender,
            [out_dev.watch(), in_dev.watch(), rec_streams.watch()],
            |out| {
                let _ = out.send(StatusHubCmd::AudioDevicesChanged);
            }
        );
    }

    if let Some(battery) = services.battery.as_ref() {
        let pct = battery.device.percentage.clone();
        let state = battery.device.state.clone();
        let present = battery.device.is_present.clone();
        watch!(sender, [pct.watch(), state.watch(), present.watch()], |out| {
            let _ = out.send(StatusHubCmd::Refresh);
        });
    }

    if let Some(network) = services.network.as_ref() {
        let primary = network.primary.clone();
        let wifi = network.wifi.clone();
        let wired = network.wired.clone();
        watch!(
            sender,
            [primary.watch(), wifi.watch(), wired.watch()],
            |out| {
                let _ = out.send(StatusHubCmd::NetworkDevicesChanged);
            }
        );
    }

    watch_deferred!(sender, &services.bluetooth, |bt| {
        StatusHubCmd::BluetoothReady(bt)
    });

    if let Some(notification) = services.notification.as_ref() {
        let items = notification.notifications.clone();
        let dnd = notification.dnd.clone();
        watch!(sender, [items.watch(), dnd.watch()], |out| {
            let _ = out.send(StatusHubCmd::Refresh);
        });
    }
}

pub(super) fn spawn_audio_device_watchers(
    sender: &ComponentSender<StatusHubModule>,
    audio: &Arc<AudioService>,
    token: &mut WatcherToken,
) {
    let cancel = token.reset();
    if let Some(output) = audio.default_output.get() {
        let vol = output.volume.clone();
        let muted = output.muted.clone();
        watch_cancellable!(sender, cancel.clone(), [vol.watch(), muted.watch()], |out| {
            let _ = out.send(StatusHubCmd::Refresh);
        });
    }

    if let Some(input) = audio.default_input.get() {
        let muted = input.muted.clone();
        watch_cancellable!(sender, cancel.clone(), [muted.watch()], |out| {
            let _ = out.send(StatusHubCmd::Refresh);
        });
    }
}

pub(super) fn spawn_network_device_watchers(
    sender: &ComponentSender<StatusHubModule>,
    network: &Arc<NetworkService>,
    token: &mut WatcherToken,
) {
    let cancel = token.reset();
    if let Some(wifi) = network.wifi.get() {
        let enabled = wifi.enabled.clone();
        let connectivity = wifi.connectivity.clone();
        let ssid = wifi.ssid.clone();
        watch_cancellable!(
            sender,
            cancel.clone(),
            [enabled.watch(), connectivity.watch(), ssid.watch()],
            |out| {
                let _ = out.send(StatusHubCmd::Refresh);
            }
        );
    }

    if let Some(wired) = network.wired.get() {
        let connectivity = wired.connectivity.clone();
        watch_cancellable!(sender, cancel, [connectivity.watch()], |out| {
            let _ = out.send(StatusHubCmd::Refresh);
        });
    }
}

pub(super) fn spawn_bluetooth_watchers(
    sender: &ComponentSender<StatusHubModule>,
    bt: &Arc<BluetoothService>,
    token: &mut WatcherToken,
) {
    let cancel = token.reset();
    let available = bt.available.clone();
    let enabled = bt.enabled.clone();
    let connected = bt.connected.clone();
    let devices = bt.devices.clone();
    watch_cancellable!(
        sender,
        cancel,
        [
            available.watch(),
            enabled.watch(),
            connected.watch(),
            devices.watch(),
        ],
        |out| {
            let _ = out.send(StatusHubCmd::Refresh);
        }
    );
}
