use std::{collections::HashSet, sync::Arc};

use gtk4::{self as gtk, prelude::*};
use gtk4_layer_shell::{KeyboardMode, LayerShell};
use relm4::{ComponentSender, factory::FactoryVecDeque};
use tracing::warn;
use wayle_systray::core::item::TrayItem;

use super::{
    SystrayModule, SystrayMsg,
    helpers::{
        chevron_icon_name, clamp_overflow_columns, detect_popover_position, is_blacklisted,
        is_pinned, toggle_pinned_entry,
    },
    item::{SystrayItemInit, SystrayItemOutput},
    styling,
};

/// Workaround for `wayle-systray` watcher registering both a well-known
/// `org.kde.StatusNotifierItem-*` name and its unique `:1.x` bus alias.
/// Prefer well-known names when deduplicating by `(id, title)`.
fn dedup_key(id: &str, title: &str) -> Option<(String, String)> {
    if id.is_empty() {
        return None;
    }
    Some((id.to_string(), title.to_string()))
}

pub(super) fn map_item_output(output: SystrayItemOutput) -> SystrayMsg {
    match output {
        SystrayItemOutput::TogglePin { id, title } => SystrayMsg::TogglePin { id, title },
        SystrayItemOutput::MenuOpenChanged(open) => SystrayMsg::OverflowMenuOpenChanged(open),
        SystrayItemOutput::ActivatedInOverflow => SystrayMsg::OverflowItemActivated,
    }
}

impl SystrayModule {
    pub(super) fn update_items(
        &mut self,
        items: Vec<Arc<TrayItem>>,
        sender: &ComponentSender<Self>,
    ) {
        // Defer row rebuilds while a nested context menu is open inside the overflow
        // popover so we don't unparent/destroy an active GtkPopoverMenu mid-interaction.
        if self.overflow_menu_open_count > 0 && self.overflow_popover.is_visible() {
            self.pending_items = Some(items);
            return;
        }
        self.pending_items = None;

        let full_config = self.config.config();
        let config = &full_config.modules.systray;
        let collapse_enabled = config.collapse_enabled.get();
        let columns = clamp_overflow_columns(config.overflow_columns.get());

        let mut ordered = items;
        ordered.sort_by_key(|item| item.bus_name.get().starts_with(':'));

        let mut pinned_items = Vec::new();
        let mut overflow_items = Vec::new();
        let mut seen = HashSet::new();

        for item in ordered {
            if is_blacklisted(&item, config) {
                continue;
            }
            if let Some(key) = dedup_key(&item.id.get(), &item.title.get())
                && !seen.insert(key)
            {
                continue;
            }

            if collapse_enabled && !is_pinned(&item, config) {
                overflow_items.push(item);
            } else {
                pinned_items.push(item);
            }
        }

        let has_pinned = !pinned_items.is_empty();
        let has_overflow = !overflow_items.is_empty();

        {
            let mut guard = self.items.guard();
            guard.clear();
            for item in pinned_items {
                guard.push_back(SystrayItemInit {
                    item,
                    config: self.config.clone(),
                    in_overflow: false,
                    is_pinned: collapse_enabled,
                    pin_edit_mode: self.pin_edit_mode.clone(),
                });
            }
        }
        self.items.widget().set_visible(has_pinned);

        self.clear_overflow_rows();
        for chunk in overflow_items.chunks(columns) {
            let row_box = gtk::Box::new(gtk::Orientation::Horizontal, 0);
            row_box.add_css_class("systray-overflow-row");
            styling::attach_css_provider(&row_box, &self.css_provider);

            let mut row_factory = FactoryVecDeque::builder()
                .launch(row_box.clone())
                .forward(sender.input_sender(), map_item_output);

            {
                let mut guard = row_factory.guard();
                for item in chunk {
                    guard.push_back(SystrayItemInit {
                        item: item.clone(),
                        config: self.config.clone(),
                        in_overflow: true,
                        is_pinned: false,
                        pin_edit_mode: self.pin_edit_mode.clone(),
                    });
                }
            }

            self.overflow_rows_box.append(&row_box);
            self.overflow_rows.push((row_box, row_factory));
        }

        self.toggle_button.set_visible(has_overflow);
        if has_overflow {
            self.root_box.add_css_class("has-overflow");
        } else {
            self.root_box.remove_css_class("has-overflow");
        }
        if has_pinned {
            self.root_box.add_css_class("has-pinned");
        } else {
            self.root_box.remove_css_class("has-pinned");
        }
        self.sync_toggle_direction();

        if !has_overflow {
            self.set_pin_edit_mode(false);
            if self.overflow_popover.is_visible() {
                self.overflow_popover.popdown();
            }
        }

        self.visible.set(has_pinned || has_overflow);
    }

    fn clear_overflow_rows(&mut self) {
        self.overflow_menu_open_count = 0;

        for (row_box, _) in self.overflow_rows.drain(..) {
            self.overflow_rows_box.remove(&row_box);
        }
    }

    pub(super) fn sync_toggle_direction(&self) {
        let position = detect_popover_position(self.toggle_button.upcast_ref());
        self.toggle_icon
            .set_icon_name(Some(chevron_icon_name(position)));
        self.overflow_popover.set_position(position);

        for class in [
            "position-top",
            "position-bottom",
            "position-left",
            "position-right",
        ] {
            self.overflow_popover.remove_css_class(class);
        }
        let class = match position {
            gtk::PositionType::Top => "position-top",
            gtk::PositionType::Bottom => "position-bottom",
            gtk::PositionType::Left => "position-left",
            gtk::PositionType::Right => "position-right",
            _ => "position-bottom",
        };
        self.overflow_popover.add_css_class(class);
    }

    pub(super) fn toggle_overflow_popover(&mut self) {
        if self.overflow_popover.is_visible() {
            self.overflow_popover.popdown();
            return;
        }

        self.sync_toggle_direction();
        let autohide = self.config.config().bar.dropdown_autohide.get();
        self.overflow_popover.set_autohide(autohide);
        self.overflow_menu_open_count = 0;
        self.set_bar_keyboard_mode(KeyboardMode::OnDemand);
        self.toggle_button.add_css_class("active");
        self.overflow_popover.popup();
    }

    pub(super) fn handle_overflow_closed(
        &mut self,
        sender: &ComponentSender<Self>,
        root: &gtk::Box,
    ) {
        self.overflow_menu_open_count = 0;
        self.set_pin_edit_mode(false);
        self.toggle_button.remove_css_class("active");
        self.set_bar_keyboard_mode(KeyboardMode::None);
        self.flush_pending_items(sender, root);
    }

    pub(super) fn handle_overflow_menu_open_changed(
        &mut self,
        open: bool,
        sender: &ComponentSender<Self>,
        root: &gtk::Box,
    ) {
        // Do NOT toggle overflow_popover.set_autohide() while it is mapped: in GTK4,
        // changing autohide destroys and recreates the parent GdkPopup underneath its
        // child GtkPopoverMenu, triggering GDK_IS_POPUP failures and stuck grabs.
        if open {
            self.overflow_menu_open_count = self.overflow_menu_open_count.saturating_add(1);
        } else {
            self.overflow_menu_open_count = self.overflow_menu_open_count.saturating_sub(1);
            if self.overflow_menu_open_count == 0 {
                self.flush_pending_items(sender, root);
            }
        }
    }

    fn flush_pending_items(&mut self, sender: &ComponentSender<Self>, root: &gtk::Box) {
        if let Some(items) = self.pending_items.take() {
            self.update_items(items, sender);
            if let Some(parent) = root.parent() {
                parent.set_visible(self.visible.get());
            }
            wayle_widgets::prelude::force_window_resize(root);
        }
    }

    pub(super) fn set_pin_edit_mode(&mut self, enabled: bool) {
        self.pin_edit_mode.set(enabled);
        if enabled {
            self.root_box.add_css_class("pin-edit-mode");
            self.overflow_panel.add_css_class("pin-edit-mode");
            self.pin_mode_button.add_css_class("active");
        } else {
            self.root_box.remove_css_class("pin-edit-mode");
            self.overflow_panel.remove_css_class("pin-edit-mode");
            self.pin_mode_button.remove_css_class("active");
        }
    }

    pub(super) fn toggle_pin_item(&self, id: &str, title: &str) {
        let config_service = self.config.clone();
        let pinned_prop = config_service.config().modules.systray.pinned.clone();
        let current = pinned_prop.get();
        let next = toggle_pinned_entry(&current, id, title);
        pinned_prop.set(next);

        tokio::spawn(async move {
            if let Err(error) = config_service.save().await {
                warn!(error = %error, "failed to persist systray pinned list");
            }
        });
    }

    fn set_bar_keyboard_mode(&self, mode: KeyboardMode) {
        let Some(window) = self
            .toggle_button
            .root()
            .and_then(|root| root.downcast::<gtk::Window>().ok())
        else {
            return;
        };

        window.set_keyboard_mode(mode);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedup_skips_matching_id_and_title() {
        let mut seen = HashSet::new();
        assert!(dedup_key("vicinae", "Vicinae").is_some_and(|k| seen.insert(k)));
        assert!(!dedup_key("vicinae", "Vicinae").is_some_and(|k| seen.insert(k)));
    }

    #[test]
    fn dedup_returns_none_for_empty_id_and_keeps_distinct_titles() {
        assert_eq!(dedup_key("", ""), None);
        let mut seen = HashSet::new();
        assert!(dedup_key("app", "One").is_some_and(|k| seen.insert(k)));
        assert!(dedup_key("app", "Two").is_some_and(|k| seen.insert(k)));
    }
}
