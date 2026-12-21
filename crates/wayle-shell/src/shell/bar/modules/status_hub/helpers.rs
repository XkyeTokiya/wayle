use wayle_battery::types::DeviceState;
use wayle_config::schemas::modules::{
    HubBatteryMode, HubBluetoothMode, HubMicrophoneMode, HubNetworkMode, HubNotificationMode,
    HubVolumeMode,
};
use wayle_network::types::states::NetworkStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SlotTone {
    Normal,
    Danger,
    Good,
    Info,
    Warn,
}

impl SlotTone {
    pub(super) fn css_class(self) -> Option<&'static str> {
        match self {
            Self::Normal => None,
            Self::Danger => Some("tone-danger"),
            Self::Good => Some("tone-good"),
            Self::Info => Some("tone-info"),
            Self::Warn => Some("tone-warn"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SlotView {
    pub(super) visible: bool,
    pub(super) conditional: bool,
    pub(super) icon: &'static str,
    pub(super) label: Option<String>,
    pub(super) tooltip: String,
    pub(super) tone: SlotTone,
    pub(super) pulse: bool,
    pub(super) dot: bool,
}

impl SlotView {
    fn hidden() -> Self {
        Self {
            visible: false,
            conditional: false,
            icon: "",
            label: None,
            tooltip: String::new(),
            tone: SlotTone::Normal,
            pulse: false,
            dot: false,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct NetworkSnapshot {
    pub(super) wifi_available: bool,
    pub(super) wifi_enabled: bool,
    pub(super) wifi_status: NetworkStatus,
    pub(super) wifi_ssid: Option<String>,
    pub(super) wired_available: bool,
    pub(super) wired_status: NetworkStatus,
}

impl Default for NetworkSnapshot {
    fn default() -> Self {
        Self {
            wifi_available: false,
            wifi_enabled: false,
            wifi_status: NetworkStatus::Disconnected,
            wifi_ssid: None,
            wired_available: false,
            wired_status: NetworkStatus::Disconnected,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct HubSnapshot {
    pub(super) network: NetworkSnapshot,
    pub(super) network_service_present: bool,
    pub(super) mic_available: bool,
    pub(super) mic_active: bool,
    pub(super) mic_muted: bool,
    pub(super) mic_app_label: Option<String>,
    pub(super) bt_available: bool,
    pub(super) bt_enabled: bool,
    pub(super) bt_connected_count: usize,
    pub(super) bt_connected_label: Option<String>,
    pub(super) battery_present: bool,
    pub(super) battery_percent: f64,
    pub(super) battery_state: DeviceState,
    pub(super) volume_available: bool,
    pub(super) volume_percent: u16,
    pub(super) volume_muted: bool,
    pub(super) notif_available: bool,
    pub(super) notif_count: usize,
    pub(super) notif_dnd: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct HubPolicy {
    pub(super) network: HubNetworkMode,
    pub(super) microphone: HubMicrophoneMode,
    pub(super) bluetooth: HubBluetoothMode,
    pub(super) battery: HubBatteryMode,
    pub(super) volume: HubVolumeMode,
    pub(super) notifications: HubNotificationMode,
    pub(super) show_labels: bool,
    pub(super) group_divider: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HubView {
    pub(super) network: SlotView,
    pub(super) microphone: SlotView,
    pub(super) bluetooth: SlotView,
    pub(super) battery: SlotView,
    pub(super) volume: SlotView,
    pub(super) notifications: SlotView,
    pub(super) show_divider: bool,
    pub(super) any_visible: bool,
}

pub(super) fn is_network_offline(net: &NetworkSnapshot) -> bool {
    let wifi_offline =
        !net.wifi_available || !net.wifi_enabled || net.wifi_status == NetworkStatus::Disconnected;
    let wired_offline = !net.wired_available || net.wired_status == NetworkStatus::Disconnected;
    wifi_offline && wired_offline
}

pub(super) fn compute_hub_view(snap: &HubSnapshot, policy: HubPolicy) -> HubView {
    let network = compute_network(&snap.network, snap.network_service_present, policy);
    let microphone = compute_microphone(snap, policy);
    let bluetooth = compute_bluetooth(snap, policy);
    let battery = compute_battery(snap, policy);
    let volume = compute_volume(snap, policy);
    let notifications = compute_notifications(snap, policy);

    let has_conditional = [
        &network,
        &microphone,
        &bluetooth,
        &battery,
        &volume,
        &notifications,
    ]
    .iter()
    .any(|s| s.visible && s.conditional);

    let has_pinned = [
        &network,
        &microphone,
        &bluetooth,
        &battery,
        &volume,
        &notifications,
    ]
    .iter()
    .any(|s| s.visible && !s.conditional);

    let show_divider = policy.group_divider && has_conditional && has_pinned;
    let any_visible = has_conditional || has_pinned;

    HubView {
        network,
        microphone,
        bluetooth,
        battery,
        volume,
        notifications,
        show_divider,
        any_visible,
    }
}

fn compute_network(net: &NetworkSnapshot, service_present: bool, policy: HubPolicy) -> SlotView {
    if !service_present {
        return SlotView::hidden();
    }

    let offline = is_network_offline(net);
    let visible = match policy.network {
        HubNetworkMode::Always => true,
        HubNetworkMode::WhenOffline => offline,
        HubNetworkMode::Hidden => false,
    };
    if !visible {
        return SlotView::hidden();
    }

    let wifi_connected =
        net.wifi_available && net.wifi_enabled && net.wifi_status == NetworkStatus::Connected;
    let wired_connected = net.wired_available && net.wired_status == NetworkStatus::Connected;

    let (icon, tone, label, tooltip) = if offline {
        (
            "ld-unplug-symbolic",
            SlotTone::Danger,
            policy.show_labels.then(|| String::from("断网")),
            String::from("有线与无线均已断开"),
        )
    } else if wired_connected {
        (
            "ld-globe-symbolic",
            SlotTone::Normal,
            None,
            String::from("有线网络已连接"),
        )
    } else if wifi_connected {
        let tip = net
            .wifi_ssid
            .as_deref()
            .filter(|s| !s.is_empty())
            .map_or_else(
                || String::from("Wi-Fi 已连接"),
                |ssid| format!("Wi-Fi：{ssid}"),
            );
        ("ld-wifi-symbolic", SlotTone::Info, None, tip)
    } else {
        (
            "ld-globe-symbolic",
            SlotTone::Warn,
            None,
            String::from("正在连接网络…"),
        )
    };

    SlotView {
        visible: true,
        conditional: policy.network != HubNetworkMode::Always,
        icon,
        label,
        tooltip,
        tone,
        pulse: false,
        dot: false,
    }
}

fn compute_microphone(snap: &HubSnapshot, policy: HubPolicy) -> SlotView {
    if !snap.mic_available {
        return SlotView::hidden();
    }

    let visible = match policy.microphone {
        HubMicrophoneMode::Always => true,
        HubMicrophoneMode::WhenActive => snap.mic_active,
        HubMicrophoneMode::Hidden => false,
    };
    if !visible {
        return SlotView::hidden();
    }

    let (icon, tone, tooltip) = if snap.mic_active {
        let tip = snap
            .mic_app_label
            .as_deref()
            .filter(|s| !s.is_empty())
            .map_or_else(
                || String::from("麦克风正在被使用 · 中键静音"),
                |app| format!("麦克风使用中：{app} · 中键静音"),
            );
        ("ld-mic-symbolic", SlotTone::Danger, tip)
    } else if snap.mic_muted {
        (
            "ld-mic-off-symbolic",
            SlotTone::Warn,
            String::from("麦克风已静音 · 中键取消静音"),
        )
    } else {
        (
            "ld-mic-symbolic",
            SlotTone::Normal,
            String::from("麦克风空闲 · 中键静音"),
        )
    };

    SlotView {
        visible: true,
        conditional: policy.microphone != HubMicrophoneMode::Always,
        icon,
        label: None,
        tooltip,
        tone,
        pulse: snap.mic_active,
        dot: snap.mic_active,
    }
}

fn compute_bluetooth(snap: &HubSnapshot, policy: HubPolicy) -> SlotView {
    if !snap.bt_available {
        return SlotView::hidden();
    }

    let connected = snap.bt_enabled && snap.bt_connected_count > 0;
    let visible = match policy.bluetooth {
        HubBluetoothMode::Always => true,
        HubBluetoothMode::WhenConnected => connected,
        HubBluetoothMode::Hidden => false,
    };
    if !visible {
        return SlotView::hidden();
    }

    let (icon, tone, tooltip) = if connected {
        let tip = snap
            .bt_connected_label
            .as_deref()
            .filter(|s| !s.is_empty())
            .map_or_else(
                || format!("蓝牙已连接 {} 台设备", snap.bt_connected_count),
                |name| format!("蓝牙已连接：{name}"),
            );
        ("ld-bluetooth-connected-symbolic", SlotTone::Info, tip)
    } else if !snap.bt_enabled {
        (
            "ld-bluetooth-off-symbolic",
            SlotTone::Normal,
            String::from("蓝牙已关闭"),
        )
    } else {
        (
            "ld-bluetooth-symbolic",
            SlotTone::Normal,
            String::from("蓝牙已开启（无设备）"),
        )
    };

    SlotView {
        visible: true,
        conditional: policy.bluetooth != HubBluetoothMode::Always,
        icon,
        label: None,
        tooltip,
        tone,
        pulse: false,
        dot: false,
    }
}

fn compute_battery(snap: &HubSnapshot, policy: HubPolicy) -> SlotView {
    if !snap.battery_present || matches!(snap.battery_state, DeviceState::Unknown) {
        return SlotView::hidden();
    }

    let pct = snap.battery_percent.round().clamp(0.0, 100.0) as u8;
    let charging = matches!(
        snap.battery_state,
        DeviceState::Charging | DeviceState::PendingCharge
    );
    let low = pct <= 20;

    let visible = match policy.battery {
        HubBatteryMode::Always => true,
        HubBatteryMode::WhenLow => low || charging,
        HubBatteryMode::Hidden => false,
    };
    if !visible {
        return SlotView::hidden();
    }

    let (icon, tone, tooltip) = if charging {
        (
            "ld-battery-charging-symbolic",
            SlotTone::Good,
            format!("电量 {pct}%（充电中）"),
        )
    } else if low {
        (
            "ld-battery-low-symbolic",
            SlotTone::Danger,
            format!("电量 {pct}%（电量偏低）"),
        )
    } else if pct <= 65 {
        (
            "ld-battery-medium-symbolic",
            SlotTone::Normal,
            format!("电量 {pct}%"),
        )
    } else {
        (
            "ld-battery-full-symbolic",
            SlotTone::Normal,
            format!("电量 {pct}%"),
        )
    };

    SlotView {
        visible: true,
        conditional: policy.battery != HubBatteryMode::Always,
        icon,
        label: policy.show_labels.then(|| format!("{pct}%")),
        tooltip,
        tone,
        pulse: false,
        dot: false,
    }
}

fn compute_volume(snap: &HubSnapshot, policy: HubPolicy) -> SlotView {
    if !snap.volume_available {
        return SlotView::hidden();
    }

    let visible = match policy.volume {
        HubVolumeMode::Always => true,
        HubVolumeMode::WhenMuted => snap.volume_muted,
        HubVolumeMode::Hidden => false,
    };
    if !visible {
        return SlotView::hidden();
    }

    let pct = snap.volume_percent;
    let (icon, tone, label, tooltip) = if snap.volume_muted || pct == 0 {
        (
            "ld-volume-x-symbolic",
            SlotTone::Danger,
            policy.show_labels.then(|| String::from("静音")),
            format!("音量 {pct}%（已静音） · 滚轮调节 / 中键静音"),
        )
    } else if pct < 50 {
        (
            "ld-volume-1-symbolic",
            SlotTone::Normal,
            policy.show_labels.then(|| format!("{pct}%")),
            format!("音量 {pct}% · 滚轮调节 / 中键静音"),
        )
    } else {
        (
            "ld-volume-2-symbolic",
            SlotTone::Normal,
            policy.show_labels.then(|| format!("{pct}%")),
            format!("音量 {pct}% · 滚轮调节 / 中键静音"),
        )
    };

    SlotView {
        visible: true,
        conditional: policy.volume != HubVolumeMode::Always,
        icon,
        label,
        tooltip,
        tone,
        pulse: false,
        dot: false,
    }
}

fn compute_notifications(snap: &HubSnapshot, policy: HubPolicy) -> SlotView {
    if !snap.notif_available {
        return SlotView::hidden();
    }

    let visible = match policy.notifications {
        HubNotificationMode::Always => true,
        HubNotificationMode::WhenUnread => snap.notif_count > 0 || snap.notif_dnd,
        HubNotificationMode::Hidden => false,
    };
    if !visible {
        return SlotView::hidden();
    }

    let (icon, tone, label, tooltip) = if snap.notif_dnd {
        (
            "ld-bell-off-symbolic",
            SlotTone::Warn,
            (policy.show_labels && snap.notif_count > 0).then(|| snap.notif_count.to_string()),
            String::from("勿扰模式已开启 · 中键切换"),
        )
    } else if snap.notif_count > 0 {
        (
            "ld-bell-dot-symbolic",
            SlotTone::Danger,
            policy.show_labels.then(|| snap.notif_count.to_string()),
            format!("{} 条未读通知 · 中键勿扰", snap.notif_count),
        )
    } else {
        (
            "ld-bell-symbolic",
            SlotTone::Normal,
            None,
            String::from("暂无未读通知 · 中键勿扰"),
        )
    };

    SlotView {
        visible: true,
        conditional: policy.notifications != HubNotificationMode::Always,
        icon,
        label,
        tooltip,
        tone,
        pulse: false,
        dot: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_policy() -> HubPolicy {
        HubPolicy {
            network: HubNetworkMode::WhenOffline,
            microphone: HubMicrophoneMode::WhenActive,
            bluetooth: HubBluetoothMode::Hidden,
            battery: HubBatteryMode::Always,
            volume: HubVolumeMode::Always,
            notifications: HubNotificationMode::Always,
            show_labels: true,
            group_divider: false,
        }
    }

    fn base_snapshot() -> HubSnapshot {
        HubSnapshot {
            network: NetworkSnapshot {
                wired_available: true,
                wired_status: NetworkStatus::Connected,
                ..NetworkSnapshot::default()
            },
            network_service_present: true,
            mic_available: true,
            mic_active: false,
            mic_muted: false,
            mic_app_label: None,
            bt_available: true,
            bt_enabled: true,
            bt_connected_count: 0,
            bt_connected_label: None,
            battery_present: true,
            battery_percent: 80.0,
            battery_state: DeviceState::Discharging,
            volume_available: true,
            volume_percent: 35,
            volume_muted: false,
            notif_available: true,
            notif_count: 0,
            notif_dnd: false,
        }
    }

    #[test]
    fn daily_defaults_show_only_battery_volume_notifications() {
        let view = compute_hub_view(&base_snapshot(), default_policy());
        assert!(!view.network.visible);
        assert!(!view.microphone.visible);
        assert!(!view.bluetooth.visible);
        assert!(view.battery.visible);
        assert!(view.volume.visible);
        assert!(view.notifications.visible);
        assert!(!view.show_divider);
        assert!(view.any_visible);
    }

    #[test]
    fn network_appears_only_when_both_wired_and_wifi_are_offline() {
        let mut snap = base_snapshot();
        snap.network.wired_status = NetworkStatus::Disconnected;
        snap.network.wifi_available = true;
        snap.network.wifi_enabled = true;
        snap.network.wifi_status = NetworkStatus::Connected;
        assert!(!compute_hub_view(&snap, default_policy()).network.visible);

        snap.network.wifi_status = NetworkStatus::Disconnected;
        let view = compute_hub_view(&snap, default_policy());
        assert!(view.network.visible);
        assert!(view.network.conditional);
        assert_eq!(view.network.icon, "ld-unplug-symbolic");
        assert_eq!(view.network.tone, SlotTone::Danger);
        assert_eq!(view.network.label.as_deref(), Some("断网"));
    }

    #[test]
    fn mic_appears_when_active_with_pulse_and_dot() {
        let mut snap = base_snapshot();
        snap.mic_active = true;
        snap.mic_app_label = Some(String::from("OBS"));
        let view = compute_hub_view(&snap, default_policy());
        assert!(view.microphone.visible);
        assert!(view.microphone.conditional);
        assert!(view.microphone.pulse);
        assert!(view.microphone.dot);
        assert!(view.microphone.tooltip.contains("OBS"));
    }

    #[test]
    fn group_divider_only_shows_when_both_groups_present_and_enabled() {
        let mut policy = default_policy();
        policy.group_divider = true;
        assert!(!compute_hub_view(&base_snapshot(), policy).show_divider);

        let mut snap = base_snapshot();
        snap.mic_active = true;
        assert!(compute_hub_view(&snap, policy).show_divider);
    }

    #[test]
    fn icons_only_hides_labels() {
        let mut policy = default_policy();
        policy.show_labels = false;
        let view = compute_hub_view(&base_snapshot(), policy);
        assert_eq!(view.battery.label, None);
        assert_eq!(view.volume.label, None);
    }
}
