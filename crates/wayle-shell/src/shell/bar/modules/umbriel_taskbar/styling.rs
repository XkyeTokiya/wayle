//! Live CSS provider applied to each `UmbrielTaskbar` component instance.

use std::sync::Arc;

use relm4::gtk;
use wayle_config::{ConfigService, schemas::styling::ThemeProvider};
use wayle_widgets::{prelude::BarSettings, styling::resolve_color};

const REM_BASE: f32 = 16.0;
const ICON_BASE_REM: f32 = 1.2;
const LABEL_BASE_REM: f32 = 0.9;

fn rem_to_px_rounded(rem: f32, scale: f32) -> i32 {
    (rem * scale * REM_BASE).round() as i32
}

pub(super) fn apply_styling(
    provider: &gtk::CssProvider,
    config_service: &Arc<ConfigService>,
    settings: &BarSettings,
) {
    let config = config_service.config();
    let tb_config = &config.modules.umbriel_taskbar;
    let is_wayle_theme = matches!(config.styling.theme_provider.get(), ThemeProvider::Wayle);

    let active_color = resolve_color(&tb_config.active_color, is_wayle_theme);
    let inactive_color = resolve_color(&tb_config.inactive_color, is_wayle_theme);
    let urgent_color = resolve_color(&tb_config.urgent_color, is_wayle_theme);
    let container_bg_color = resolve_color(&tb_config.container_bg_color, is_wayle_theme);
    let border_color = resolve_color(&tb_config.border_color, is_wayle_theme);
    let border_width = settings.border_width.get();

    let bar_scale = config.bar.scale.get().value();
    let icon_size_px =
        rem_to_px_rounded(ICON_BASE_REM * tb_config.icon_size.get().value(), bar_scale);
    let label_size_px =
        rem_to_px_rounded(LABEL_BASE_REM * tb_config.label_size.get().value(), bar_scale);

    let css = format!(
        ".umbriel-taskbar {{             --tb-active-color: {active_color};             --tb-inactive-color: {inactive_color};             --tb-urgent-color: {urgent_color};             --tb-container-bg-color: {container_bg_color};             --tb-border-color: {border_color};             --tb-border-width: {border_width}px;             --tb-icon-size-px: {icon_size_px};             --tb-label-size-px: {label_size_px};         }}"
    );

    provider.load_from_string(&css);
}
