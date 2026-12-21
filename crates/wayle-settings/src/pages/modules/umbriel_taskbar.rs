//! Umbriel taskbar module settings.

use wayle_config::Config;

use crate::{
    editors::{
        color_value::color_value,
        enum_select::enum_select,
        number::{number_u32, scale, spacing},
        text::text,
        toggle::toggle,
        toml_editor::toml_editor,
    },
    pages::{
        nav::LeafEntry,
        spec::{SectionSpec, page_spec},
    },
};

pub(crate) fn entry(config: &Config) -> LeafEntry {
    let module = &config.modules.umbriel_taskbar;

    LeafEntry {
        id: "umbriel-taskbar",
        i18n_key: "settings-nav-umbriel-taskbar",
        icon: "ld-app-window-symbolic",
        spec: page_spec(
            "settings-page-umbriel-taskbar",
            vec![
                SectionSpec {
                    title_key: "settings-section-general",
                    items: vec![
                        toggle(&module.monitor_specific),
                        enum_select(&module.workspace_scope),
                        toggle(&module.show_minimized),
                        toggle(&module.middle_click_close),
                    ],
                },
                SectionSpec {
                    title_key: "settings-section-display",
                    items: vec![
                        enum_select(&module.display_mode),
                        enum_select(&module.label_source),
                        number_u32(&module.label_max_length),
                    ],
                },
                SectionSpec {
                    title_key: "settings-section-sizing",
                    items: vec![
                        spacing(&module.item_gap),
                        scale(&module.icon_size),
                        scale(&module.label_size),
                    ],
                },
                SectionSpec {
                    title_key: "settings-section-mappings",
                    items: vec![
                        text(&module.icon_fallback),
                        toml_editor(
                            &module.app_icon_map,
                            "app-icon-map",
                            &config.styling.palette.bg,
                        ),
                    ],
                },
                SectionSpec {
                    title_key: "settings-section-bar-display",
                    items: vec![toggle(&module.border_show)],
                },
                SectionSpec {
                    title_key: "settings-section-colors",
                    items: vec![
                        color_value(&module.active_color),
                        color_value(&module.inactive_color),
                        color_value(&module.urgent_color),
                        color_value(&module.container_bg_color),
                        color_value(&module.border_color),
                    ],
                },
            ],
        ),
    }
}
