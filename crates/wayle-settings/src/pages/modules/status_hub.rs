//! Aggregated status hub module settings.

use wayle_config::Config;

use crate::{
    editors::{
        color_value::color_value,
        enum_select::enum_select,
        number::{scale, spacing},
        toggle::toggle,
    },
    pages::{
        nav::LeafEntry,
        spec::{SectionSpec, page_spec},
    },
};

pub(crate) fn entry(config: &Config) -> LeafEntry {
    let module = &config.modules.status_hub;

    LeafEntry {
        id: "status-hub",
        i18n_key: "settings-nav-status-hub",
        icon: "ld-layout-grid-symbolic",
        spec: page_spec(
            "settings-page-status-hub",
            vec![
                SectionSpec {
                    title_key: "settings-section-general",
                    items: vec![
                        toggle(&module.show_labels),
                        toggle(&module.group_divider),
                        scale(&module.icon_scale),
                        spacing(&module.item_gap),
                        spacing(&module.internal_padding),
                    ],
                },
                SectionSpec {
                    title_key: "settings-section-behavior",
                    items: vec![
                        enum_select(&module.network),
                        enum_select(&module.microphone),
                        enum_select(&module.bluetooth),
                        enum_select(&module.battery),
                        enum_select(&module.volume),
                        enum_select(&module.notifications),
                    ],
                },
                SectionSpec {
                    title_key: "settings-section-bar-display",
                    items: vec![toggle(&module.border_show)],
                },
                SectionSpec {
                    title_key: "settings-section-colors",
                    items: vec![
                        color_value(&module.border_color),
                        color_value(&module.button_bg_color),
                    ],
                },
            ],
        ),
    }
}
