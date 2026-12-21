//! [`UmbrielTaskbar`] private impl methods: rebuild, border classes, window actions.

use std::collections::HashSet;

use gtk::prelude::*;
use relm4::gtk;
use tracing::warn;
use wayle_config::schemas::bar::BorderLocation;

use super::{
    UmbrielTaskbar,
    button::{TaskbarIcon, UmbrielTaskbarButtonInit},
    helpers::{self, FilterContext},
};

const REM_BASE_PX: f32 = 16.0;
const ICON_BASE_REM: f32 = 1.2;

impl UmbrielTaskbar {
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

    pub(super) fn item_gap_px(&self) -> i32 {
        let config = self.config.config();
        let scale = config.bar.scale.get().value();
        (config.modules.umbriel_taskbar.item_gap.get().value() * scale * REM_BASE_PX).round() as i32
    }

    fn icon_size_px(&self) -> i32 {
        let config = self.config.config();
        let bar_scale = config.bar.scale.get().value();
        let icon_scale = config.modules.umbriel_taskbar.icon_size.get().value();
        (ICON_BASE_REM * icon_scale * bar_scale * REM_BASE_PX).round() as i32
    }

    fn resolve_window_icon(
        &mut self,
        app_id: &str,
        title: &str,
        user_map: &std::collections::BTreeMap<String, String>,
        fallback: &str,
    ) -> TaskbarIcon {
        if let Some(override_name) = helpers::resolve_user_icon_override(app_id, title, user_map) {
            return TaskbarIcon::Name(override_name);
        }

        if !app_id.is_empty() {
            let cached = if let Some(entry) = self.icon_cache.get(app_id) {
                entry.clone()
            } else {
                let theme = gtk::gdk::Display::default()
                    .map(|display| gtk::IconTheme::for_display(&display));
                let resolved = helpers::lookup_desktop_icon(app_id, theme.as_ref());
                self.icon_cache.insert(app_id.to_string(), resolved.clone());
                resolved
            };

            if let Some(gicon) = cached {
                return TaskbarIcon::GIcon(gicon);
            }
        }

        TaskbarIcon::Name(helpers::resolve_fallback_icon(app_id, fallback))
    }

    pub(super) fn rebuild_buttons(&mut self) {
        let workspaces = self.umbriel.workspaces();
        let windows = self.umbriel.windows();
        let active_ws_ids: HashSet<String> = workspaces
            .iter()
            .filter(|ws| ws.active)
            .map(|ws| ws.id.clone())
            .collect();

        let (
            displayed,
            display_mode,
            label_source,
            label_max_length,
            fallback_icon,
            app_icon_map,
            border_show,
        ) = {
            let config = self.config.config();
            let tb_config = &config.modules.umbriel_taskbar;
            let displayed = helpers::collect_displayed(
                windows,
                &workspaces,
                &FilterContext {
                    monitor_specific: tb_config.monitor_specific.get(),
                    bar_monitor: self.bar_monitor(),
                    workspace_scope: tb_config.workspace_scope.get(),
                    show_minimized: tb_config.show_minimized.get(),
                },
            );
            (
                displayed,
                tb_config.display_mode.get(),
                tb_config.label_source.get(),
                tb_config.label_max_length.get(),
                tb_config.icon_fallback.get(),
                tb_config.app_icon_map.get(),
                tb_config.border_show.get(),
            )
        };
        let icon_size_px = self.icon_size_px();
        let is_vertical = self.is_vertical();

        self.has_windows = !displayed.is_empty();

        let mut inits = Vec::with_capacity(displayed.len());
        for win in &displayed {
            let icon = self.resolve_window_icon(&win.app_id, &win.title, &app_icon_map, &fallback_icon);
            let label = helpers::label_for(win, label_source, label_max_length);
            let tooltip = helpers::tooltip_for(win);
            let is_other_workspace = !active_ws_ids.contains(&win.workspace);

            inits.push(UmbrielTaskbarButtonInit {
                id: win.id.clone(),
                icon,
                icon_size_px,
                label,
                tooltip,
                display_mode,
                is_active: win.active,
                is_focused: win.focused,
                is_urgent: win.urgent,
                is_minimized: win.minimized,
                is_other_workspace,
                is_vertical,
            });
        }

        {
            let mut guard = self.buttons.guard();
            guard.clear();
            for init in inits {
                guard.push_back(init);
            }
        }

        self.update_border_classes(border_show);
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

        if show_border
            && let Some(class) = self.settings.border_location.get().css_class()
        {
            container.add_css_class(class);
        }
    }

    pub(super) fn focus_window(&self, window_id: String) {
        let umbriel = self.umbriel.clone();
        tokio::spawn(async move {
            if let Err(err) = umbriel.focus_window(&window_id).await {
                warn!(window_id = %window_id, error = %err, "umbriel window-focus failed");
            }
        });
    }

    pub(super) fn close_window(&self, window_id: String) {
        let umbriel = self.umbriel.clone();
        tokio::spawn(async move {
            if let Err(err) = umbriel.close_window(&window_id).await {
                warn!(window_id = %window_id, error = %err, "umbriel window-close failed");
            }
        });
    }
}
