//! [`UmbrielWorkspaces`] private impl methods: rebuild, border classes, action dispatch.

use std::collections::{BTreeMap, HashSet};

use gtk::prelude::*;
use relm4::{ComponentSender, gtk};
use tokio_util::sync::CancellationToken;
use tracing::warn;
use wayle_config::{
    ClickAction,
    schemas::{
        bar::BorderLocation,
        modules::{
            ActiveIndicator, DisplayMode, LabelStrategy, NiriWorkspaceMap, UrgentMode,
            WorkspaceClickAction,
        },
    },
};

use super::{
    BLINK_INTERVAL, UmbrielWorkspaces, UmbrielWorkspacesCmd,
    button::{AppIconInit, UmbrielWorkspaceButtonInit},
    helpers::{self, FilterContext},
};
use crate::{
    process,
    services::umbriel::{UmbrielWindow, UmbrielWorkspace},
    shell::bar::dropdowns,
};

const REM_BASE_PX: f32 = 16.0;

impl UmbrielWorkspaces {
    pub(super) fn bar_monitor(&self) -> Option<&str> {
        self.settings.monitor_name.as_deref()
    }

    pub(super) fn is_vertical(&self) -> bool {
        self.settings.is_vertical.get()
    }

    pub(super) fn orientation(&self) -> gtk::Orientation {
        if self.is_vertical() {
            gtk::Orientation::Vertical
        } else {
            gtk::Orientation::Horizontal
        }
    }

    pub(super) fn rebuild_buttons(&mut self) {
        let workspaces = self.umbriel.workspaces();
        let windows = self.umbriel.windows();
        let config = self.config.config();
        let ws_config = &config.modules.umbriel_workspaces;

        let ignore_patterns = ws_config.workspace_ignore.get();
        let ctx = FilterContext {
            monitor_specific: ws_config.monitor_specific.get(),
            bar_monitor: self.bar_monitor(),
            min_workspace_count: u32::from(ws_config.min_workspace_count.get()),
            show_empty: ws_config.show_empty.get(),
            ignore_patterns: &ignore_patterns,
        };

        let displayed = helpers::collect_displayed(workspaces, &ctx);

        let urgent_show = ws_config.urgent_show.get();
        self.urgent_present = urgent_show && any_urgent(&displayed, &windows);

        let layout = ButtonLayout {
            label_strategy: ws_config.label_strategy.get(),
            display_mode: ws_config.display_mode.get(),
            active_indicator: ws_config.active_indicator.get(),
            urgent_show,
            urgent_mode: ws_config.urgent_mode.get(),
            is_vertical: self.is_vertical(),
            app_icons_show: ws_config.app_icons_show.get(),
            divider: ws_config.divider.get(),
            icon_gap_px: (ws_config.icon_gap.get().value() * REM_BASE_PX).round() as i32,
            empty_icon: ws_config.app_icons_empty.get(),
            app_icons_dedupe: ws_config.app_icons_dedupe.get(),
            app_icons_fallback: ws_config.app_icons_fallback.get(),
            app_icon_map: ws_config.app_icon_map.get(),
            workspace_map: ws_config.workspace_map.get(),
            blink_on: self.blink_on,
        };

        {
            let mut guard = self.buttons.guard();
            guard.clear();
            for ws in &displayed {
                let init = build_button_init(ws, &layout, &windows);
                guard.push_back(init);
            }
        }

        self.update_border_classes(ws_config.border_show.get());
    }

    pub(super) fn sync_blink(&mut self, sender: &ComponentSender<UmbrielWorkspaces>) {
        match (self.urgent_present, self.blink_token.is_some()) {
            (true, false) => self.start_blink_timer(sender),
            (false, true) => self.stop_blink_timer(),
            _ => {}
        }
    }

    fn start_blink_timer(&mut self, sender: &ComponentSender<UmbrielWorkspaces>) {
        self.stop_blink_timer();
        self.blink_on = true;

        let token = CancellationToken::new();
        let cancel = token.clone();
        self.blink_token = Some(token);

        sender.command(move |out, shutdown| async move {
            let shutdown_fut = shutdown.wait();
            tokio::pin!(shutdown_fut);

            let mut interval = tokio::time::interval(BLINK_INTERVAL);
            interval.tick().await;

            loop {
                tokio::select! {
                    () = &mut shutdown_fut => break,
                    () = cancel.cancelled() => break,
                    _ = interval.tick() => {
                        let _ = out.send(UmbrielWorkspacesCmd::BlinkTick);
                    }
                }
            }
        });
    }

    fn stop_blink_timer(&mut self) {
        if let Some(token) = self.blink_token.take() {
            token.cancel();
        }
        self.blink_on = false;
    }

    fn update_border_classes(&self, show_border: bool) {
        let container = self.buttons.widget();

        for location in [
            BorderLocation::Top,
            BorderLocation::Bottom,
            BorderLocation::Left,
            BorderLocation::Right,
            BorderLocation::All,
        ] {
            if let Some(class) = location.css_class() {
                container.remove_css_class(class);
            }
        }

        if show_border && let Some(class) = self.settings.border_location.get().css_class() {
            container.add_css_class(class);
        }
    }

    pub(super) fn dispatch_click_action(&self, action: WorkspaceClickAction, workspace_id: &str) {
        match action {
            WorkspaceClickAction::None => {}
            WorkspaceClickAction::FocusWorkspace => self.spawn_focus_workspace(workspace_id),
            WorkspaceClickAction::FocusNext => self.spawn_focus_next(),
            WorkspaceClickAction::FocusPrevious => self.spawn_focus_previous(),
            WorkspaceClickAction::FocusLast => self.spawn_focus_previous(),
            WorkspaceClickAction::Dropdown(name) => {
                let action = ClickAction::Dropdown(name);
                dropdowns::dispatch_click_widget(&action, &self.dropdowns, self.buttons.widget());
            }
            WorkspaceClickAction::Shell(cmd) => process::run_if_set(&cmd),
        }
    }

    pub(super) fn dispatch_scroll_action(&self, action: WorkspaceClickAction) {
        match action {
            WorkspaceClickAction::None => {}
            WorkspaceClickAction::FocusWorkspace => warn!(
                "WorkspaceClickAction::FocusWorkspace requires a clicked workspace; scroll ignored"
            ),
            WorkspaceClickAction::FocusNext => self.spawn_focus_next(),
            WorkspaceClickAction::FocusPrevious => self.spawn_focus_previous(),
            WorkspaceClickAction::FocusLast => self.spawn_focus_previous(),
            WorkspaceClickAction::Dropdown(name) => {
                let action = ClickAction::Dropdown(name);
                dropdowns::dispatch_click_widget(&action, &self.dropdowns, self.buttons.widget());
            }
            WorkspaceClickAction::Shell(cmd) => process::run_if_set(&cmd),
        }
    }

    fn spawn_focus_workspace(&self, workspace_id: &str) {
        let Some(ws) = self
            .umbriel
            .workspaces()
            .into_iter()
            .find(|w| w.id == workspace_id)
        else {
            warn!(workspace_id, "umbriel workspace no longer present");
            return;
        };
        let umbriel = self.umbriel.clone();
        tokio::spawn(async move {
            if let Err(err) = umbriel.switch_workspace(&ws).await {
                warn!(error = %err, workspace_id = %ws.id, "umbriel switch_workspace failed");
            }
        });
    }

    fn spawn_focus_next(&self) {
        let umbriel = self.umbriel.clone();
        tokio::spawn(async move {
            if let Err(err) = umbriel.focus_next_workspace().await {
                warn!(error = %err, "umbriel workspace-next failed");
            }
        });
    }

    fn spawn_focus_previous(&self) {
        let umbriel = self.umbriel.clone();
        tokio::spawn(async move {
            if let Err(err) = umbriel.focus_previous_workspace().await {
                warn!(error = %err, "umbriel workspace-previous failed");
            }
        });
    }
}

struct ButtonLayout {
    label_strategy: LabelStrategy,
    display_mode: DisplayMode,
    active_indicator: ActiveIndicator,
    urgent_show: bool,
    urgent_mode: UrgentMode,
    is_vertical: bool,
    app_icons_show: bool,
    divider: String,
    icon_gap_px: i32,
    empty_icon: String,
    app_icons_dedupe: bool,
    app_icons_fallback: String,
    app_icon_map: BTreeMap<String, String>,
    workspace_map: NiriWorkspaceMap,
    blink_on: bool,
}

fn any_urgent(displayed: &[UmbrielWorkspace], windows: &[UmbrielWindow]) -> bool {
    let displayed_ids: HashSet<&str> = displayed.iter().map(|ws| ws.id.as_str()).collect();
    let urgent_workspace = displayed.iter().any(|ws| ws.urgent);
    let urgent_window = windows
        .iter()
        .any(|win| win.urgent && displayed_ids.contains(win.workspace.as_str()));
    urgent_workspace || urgent_window
}

fn build_button_init(
    ws: &UmbrielWorkspace,
    layout: &ButtonLayout,
    windows: &[UmbrielWindow],
) -> UmbrielWorkspaceButtonInit {
    let ws_windows: Vec<&UmbrielWindow> = windows
        .iter()
        .filter(|win| win.workspace == ws.id)
        .collect();

    let urgent_window_ids: HashSet<String> = if layout.blink_on {
        ws_windows
            .iter()
            .filter(|win| win.urgent)
            .map(|win| win.id.clone())
            .collect()
    } else {
        HashSet::new()
    };

    let app_icons = if layout.app_icons_show {
        collect_app_icons(
            &ws_windows,
            &layout.app_icon_map,
            &layout.app_icons_fallback,
            layout.app_icons_dedupe,
        )
    } else {
        Vec::new()
    };

    let style = helpers::workspace_style(ws, &layout.workspace_map);
    let label = style
        .and_then(|s| s.label.clone())
        .or_else(|| helpers::label_for(ws, layout.label_strategy));
    let icon = style.and_then(|s| s.icon.clone());

    UmbrielWorkspaceButtonInit {
        id: ws.id.clone(),
        name: ws.name.clone(),
        label,
        icon,
        is_active: ws.active,
        is_focused: ws.focused,
        is_urgent: ws.urgent && layout.blink_on,
        has_windows: ws.occupied,
        is_vertical: layout.is_vertical,
        display_mode: layout.display_mode,
        active_indicator: layout.active_indicator,
        urgent_show: layout.urgent_show,
        urgent_mode: layout.urgent_mode,
        show_app_icons: layout.app_icons_show,
        app_icons,
        urgent_window_ids,
        divider: layout.divider.clone(),
        icon_gap_px: layout.icon_gap_px,
        empty_icon: layout.empty_icon.clone(),
    }
}

fn collect_app_icons(
    windows: &[&UmbrielWindow],
    app_icon_map: &BTreeMap<String, String>,
    fallback: &str,
    dedupe: bool,
) -> Vec<AppIconInit> {
    let mut result: Vec<AppIconInit> = Vec::with_capacity(windows.len());
    for window in windows {
        let icon_name = helpers::resolve_app_icon(
            &window.app_id,
            &window.title,
            app_icon_map,
            fallback,
        );
        if dedupe && let Some(existing) = result.iter_mut().find(|init| init.icon_name == icon_name)
        {
            existing.window_ids.push(window.id.clone());
            continue;
        }
        result.push(AppIconInit {
            icon_name,
            window_ids: vec![window.id.clone()],
        });
    }
    result
}
