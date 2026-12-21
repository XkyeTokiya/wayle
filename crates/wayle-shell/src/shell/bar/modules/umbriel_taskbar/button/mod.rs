//! Per-window button used by the [`UmbrielTaskbar`] factory.

use gtk::{gio, prelude::*};
use relm4::{factory::FactoryComponent, prelude::*};
use wayle_config::schemas::modules::TaskbarDisplayMode;

#[derive(Debug, Clone)]
pub(crate) enum TaskbarIcon {
    Name(String),
    GIcon(gio::Icon),
}

#[derive(Debug, Clone)]
pub(crate) struct UmbrielTaskbarButtonInit {
    pub id: String,
    pub icon: TaskbarIcon,
    pub icon_size_px: i32,
    pub label: String,
    pub tooltip: Option<String>,
    pub display_mode: TaskbarDisplayMode,
    pub is_active: bool,
    pub is_focused: bool,
    pub is_urgent: bool,
    pub is_minimized: bool,
    pub is_other_workspace: bool,
    pub is_vertical: bool,
}

pub(crate) struct UmbrielTaskbarButton {
    id: String,
    icon: TaskbarIcon,
    icon_size_px: i32,
    label: String,
    tooltip: Option<String>,
    display_mode: TaskbarDisplayMode,
    is_vertical: bool,
    classes: Vec<String>,
}

#[derive(Debug)]
pub(crate) enum UmbrielTaskbarButtonInput {}

#[derive(Debug)]
pub(crate) enum UmbrielTaskbarButtonOutput {
    LeftClick(String),
    MiddleClick(String),
}

#[relm4::factory(pub(crate))]
impl FactoryComponent for UmbrielTaskbarButton {
    type Init = UmbrielTaskbarButtonInit;
    type Input = UmbrielTaskbarButtonInput;
    type Output = UmbrielTaskbarButtonOutput;
    type CommandOutput = ();
    type ParentWidget = gtk::Box;

    view! {
        #[root]
        gtk::Button {
            set_css_classes: &self.classes.iter().map(String::as_str).collect::<Vec<_>>(),
            #[watch]
            set_tooltip_text: self.tooltip.as_deref(),

            connect_clicked[sender, id = self.id.clone()] => move |_| {
                let _ = sender.output(UmbrielTaskbarButtonOutput::LeftClick(id.clone()));
            },

            gtk::Box {
                add_css_class: "taskbar-item-content",
                set_spacing: 6,
                #[watch]
                set_orientation: if self.is_vertical {
                    gtk::Orientation::Vertical
                } else {
                    gtk::Orientation::Horizontal
                },
                set_halign: gtk::Align::Center,
                set_valign: gtk::Align::Center,

                #[name = "icon_image"]
                gtk::Image {
                    add_css_class: "taskbar-item-icon",
                    #[watch]
                    set_visible: self.show_icon(),
                    #[watch]
                    set_pixel_size: self.icon_size_px,
                    set_valign: gtk::Align::Center,
                },

                gtk::Label {
                    add_css_class: "taskbar-item-label",
                    #[watch]
                    set_visible: self.show_label(),
                    #[watch]
                    set_label: &self.label,
                    set_valign: gtk::Align::Center,
                },
            },
        }
    }

    fn init_model(init: Self::Init, _index: &DynamicIndex, _sender: FactorySender<Self>) -> Self {
        let classes = compute_css_classes(&init);
        Self {
            id: init.id,
            icon: init.icon,
            icon_size_px: init.icon_size_px,
            label: init.label,
            tooltip: init.tooltip,
            display_mode: init.display_mode,
            is_vertical: init.is_vertical,
            classes,
        }
    }

    fn init_widgets(
        &mut self,
        _index: &DynamicIndex,
        root: Self::Root,
        _returned_widget: &<Self::ParentWidget as relm4::factory::FactoryView>::ReturnedWidget,
        sender: FactorySender<Self>,
    ) -> Self::Widgets {
        let widgets = view_output!();
        apply_icon(&widgets.icon_image, &self.icon);
        attach_middle_click(&root, &sender, self.id.clone());
        widgets
    }

    fn update(&mut self, msg: Self::Input, _sender: FactorySender<Self>) {
        match msg {}
    }
}

impl UmbrielTaskbarButton {
    fn show_icon(&self) -> bool {
        matches!(
            self.display_mode,
            TaskbarDisplayMode::IconOnly | TaskbarDisplayMode::IconAndLabel
        )
    }

    fn show_label(&self) -> bool {
        !self.label.is_empty()
            && matches!(
                self.display_mode,
                TaskbarDisplayMode::IconAndLabel | TaskbarDisplayMode::LabelOnly
            )
    }
}

fn apply_icon(image: &gtk::Image, icon: &TaskbarIcon) {
    match icon {
        TaskbarIcon::Name(name) => image.set_icon_name(Some(name.as_str())),
        TaskbarIcon::GIcon(gicon) => image.set_from_gicon(gicon),
    }
}

fn compute_css_classes(init: &UmbrielTaskbarButtonInit) -> Vec<String> {
    let mut classes = vec![String::from("taskbar-item")];

    if init.is_active {
        classes.push(String::from("active"));
    }
    if init.is_focused {
        classes.push(String::from("focused"));
    }
    if init.is_urgent {
        classes.push(String::from("urgent"));
    }
    if init.is_minimized {
        classes.push(String::from("minimized"));
    }
    if init.is_other_workspace {
        classes.push(String::from("other-workspace"));
    }
    if init.is_vertical {
        classes.push(String::from("vertical"));
    }

    classes
}

fn attach_middle_click(
    button: &gtk::Button,
    sender: &FactorySender<UmbrielTaskbarButton>,
    id: String,
) {
    let gesture = gtk::GestureClick::new();
    gesture.set_button(gtk::gdk::BUTTON_MIDDLE);
    let sender = sender.clone();
    gesture.connect_released(move |_, _, _, _| {
        let _ = sender.output(UmbrielTaskbarButtonOutput::MiddleClick(id.clone()));
    });
    button.add_controller(gesture);
}
