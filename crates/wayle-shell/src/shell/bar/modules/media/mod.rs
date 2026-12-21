mod factory;
mod helpers;
mod messages;
mod methods;
mod watchers;

use std::{rc::Rc, sync::Arc, time::Duration};

use gtk::prelude::*;
use relm4::prelude::*;
use wayle_config::{
    ConfigProperty, ConfigService,
    schemas::{
        modules::{MediaIconType, MediaVisibilityMode},
        styling::CssToken,
    },
};
use wayle_media::{MediaService, types::PlaybackState};
use wayle_widgets::{
    WatcherToken,
    prelude::{
        BarButton, BarButtonBehavior, BarButtonColors, BarButtonInit, BarButtonInput,
        BarButtonOutput,
    },
};

pub(crate) use self::{
    factory::Factory,
    messages::{MediaCmd, MediaInit, MediaMsg},
};
use crate::shell::bar::dropdowns::{self, DropdownRegistry};

const BAR_ART_LOGICAL_PX: i32 = 24;

pub(crate) struct MediaModule {
    bar_button: Controller<BarButton>,
    bar_button_visible: ConfigProperty<bool>,
    rich_main_button: gtk::Button,
    config: Arc<ConfigService>,
    active_player_watcher_token: WatcherToken,
    media: Arc<MediaService>,
    dropdowns: Rc<DropdownRegistry>,

    has_player: bool,
    is_visible: bool,
    visibility_mode: MediaVisibilityMode,
    show_cover_art: bool,
    show_controls: bool,
    show_progress: bool,
    show_icon: bool,
    show_label: bool,
    label_max_length: u32,

    title: String,
    artist: String,
    album: String,
    label: String,
    tooltip: Option<String>,
    icon_name: String,
    cover_art: Option<String>,
    cover_texture: Option<gtk::gdk::Texture>,
    playback_state: PlaybackState,
    position: Duration,
    length: Option<Duration>,
    can_go_previous: bool,
    can_go_next: bool,
}

#[relm4::component(pub(crate))]
impl Component for MediaModule {
    type Init = MediaInit;
    type Input = MediaMsg;
    type Output = ();
    type CommandOutput = MediaCmd;

    view! {
        gtk::Box {
            add_css_class: "media",
            #[watch]
            set_visible: model.is_visible,

            gtk::Box {
                #[watch]
                set_visible: !model.is_rich_mode(),

                #[local_ref]
                bar_button -> gtk::MenuButton {},
            },

            gtk::Overlay {
                add_css_class: "media-rich-card",
                #[watch]
                set_visible: model.is_rich_mode(),

                #[wrap(Some)]
                set_child = &gtk::Box {
                    add_css_class: "media-rich-box",
                    set_orientation: gtk::Orientation::Horizontal,
                    set_valign: gtk::Align::Center,

                    #[local_ref]
                    rich_main_button -> gtk::Button {
                        add_css_class: "media-rich-main",
                        set_cursor_from_name: Some("pointer"),
                        #[watch]
                        set_tooltip_text: model.tooltip.as_deref(),
                        connect_clicked => MediaMsg::RichMainClicked,

                        gtk::Box {
                            set_orientation: gtk::Orientation::Horizontal,
                            set_valign: gtk::Align::Center,
                            set_spacing: 6,

                            gtk::Box {
                                add_css_class: "media-rich-art-wrap",
                                set_valign: gtk::Align::Center,
                                set_overflow: gtk::Overflow::Hidden,
                                #[watch]
                                set_visible: model.show_cover_art && model.cover_texture.is_some(),

                                gtk::Image {
                                    add_css_class: "media-rich-art",
                                    set_pixel_size: BAR_ART_LOGICAL_PX,
                                    #[watch]
                                    set_paintable: model.cover_texture.as_ref(),
                                },
                            },

                            gtk::Image {
                                add_css_class: "media-rich-icon",
                                set_pixel_size: 16,
                                #[watch]
                                set_icon_name: Some(&model.icon_name),
                                #[watch]
                                set_visible: (!model.show_cover_art && model.show_icon)
                                    || (model.show_cover_art && model.cover_texture.is_none()),
                            },

                            gtk::Label {
                                add_css_class: "media-rich-label",
                                set_ellipsize: gtk::pango::EllipsizeMode::End,
                                #[watch]
                                set_visible: model.show_label,
                                #[watch]
                                set_max_width_chars: model.display_label_max_chars(),
                                #[watch]
                                set_label: &model.label,
                            },
                        },
                    },

                    gtk::Box {
                        add_css_class: "media-rich-controls",
                        set_orientation: gtk::Orientation::Horizontal,
                        set_valign: gtk::Align::Center,
                        #[watch]
                        set_visible: model.show_controls && model.has_player,

                        gtk::Button {
                            add_css_class: "media-rich-btn",
                            set_cursor_from_name: Some("pointer"),
                            #[watch]
                            set_sensitive: model.can_go_previous,
                            connect_clicked => MediaMsg::PreviousClicked,

                            gtk::Image {
                                set_icon_name: Some("ld-skip-back-symbolic"),
                                set_pixel_size: 14,
                            },
                        },

                        gtk::Button {
                            add_css_class: "media-rich-btn",
                            add_css_class: "play",
                            set_cursor_from_name: Some("pointer"),
                            connect_clicked => MediaMsg::PlayPauseClicked,

                            gtk::Image {
                                #[watch]
                                set_icon_name: Some(model.play_pause_icon()),
                                set_pixel_size: 14,
                            },
                        },

                        gtk::Button {
                            add_css_class: "media-rich-btn",
                            set_cursor_from_name: Some("pointer"),
                            #[watch]
                            set_sensitive: model.can_go_next,
                            connect_clicked => MediaMsg::NextClicked,

                            gtk::Image {
                                set_icon_name: Some("ld-skip-forward-symbolic"),
                                set_pixel_size: 14,
                            },
                        },
                    },
                },

                add_overlay = &gtk::ProgressBar {
                    add_css_class: "media-rich-progress",
                    set_valign: gtk::Align::End,
                    set_hexpand: true,
                    set_can_target: false,
                    #[watch]
                    set_visible: model.show_progress && model.has_player,
                    #[watch]
                    set_fraction: methods::progress_fraction(model.position, model.length),
                },
            },
        }
    }

    fn init(
        init: Self::Init,
        _root: Self::Root,
        sender: ComponentSender<Self>,
    ) -> ComponentParts<Self> {
        let config = init.config.config();
        let media_config = &config.modules.media;

        let initial_rich = media_config.show_cover_art.get()
            || media_config.show_controls.get()
            || media_config.show_progress.get();
        let bar_button_visible = ConfigProperty::new(!initial_rich);

        let bar_button = BarButton::builder()
            .launch(BarButtonInit {
                icon: media_config.icon_name.get().clone(),
                label: String::from("--"),
                tooltip: None,
                colors: BarButtonColors {
                    icon_color: media_config.icon_color.clone(),
                    label_color: media_config.label_color.clone(),
                    icon_background: media_config.icon_bg_color.clone(),
                    button_background: media_config.button_bg_color.clone(),
                    border_color: media_config.border_color.clone(),
                    auto_icon_color: CssToken::Blue,
                },
                behavior: BarButtonBehavior {
                    label_max_chars: media_config.label_max_length.clone(),
                    show_icon: media_config.icon_show.clone(),
                    show_label: media_config.label_show.clone(),
                    show_border: media_config.border_show.clone(),
                    visible: bar_button_visible.clone(),
                },
                settings: init.settings,
            })
            .forward(sender.input_sender(), |output| match output {
                BarButtonOutput::LeftClick => MediaMsg::LeftClick,
                BarButtonOutput::RightClick => MediaMsg::RightClick,
                BarButtonOutput::MiddleClick => MediaMsg::MiddleClick,
                BarButtonOutput::ScrollUp => MediaMsg::ScrollUp,
                BarButtonOutput::ScrollDown => MediaMsg::ScrollDown,
            });

        let rich_main_button = gtk::Button::new();
        watchers::spawn_watchers(&sender, media_config, &init.media);

        let visibility_mode = media_config.visibility_mode.get();
        let show_cover_art = media_config.show_cover_art.get();
        let show_controls = media_config.show_controls.get();
        let show_progress = media_config.show_progress.get();
        let show_icon = media_config.icon_show.get();
        let show_label = media_config.label_show.get();
        let label_max_length = media_config.label_max_length.get();
        let icon_name = media_config.icon_name.get().clone();
        let initial_visible = methods::should_be_visible(
            visibility_mode,
            false,
            PlaybackState::Stopped,
            "",
        );

        let model = Self {
            bar_button,
            bar_button_visible,
            rich_main_button: rich_main_button.clone(),
            config: init.config,
            active_player_watcher_token: WatcherToken::new(),
            media: init.media,
            dropdowns: init.dropdowns,

            has_player: false,
            is_visible: initial_visible,
            visibility_mode,
            show_cover_art,
            show_controls,
            show_progress,
            show_icon,
            show_label,
            label_max_length,

            title: String::new(),
            artist: String::new(),
            album: String::new(),
            label: String::from("--"),
            tooltip: None,
            icon_name,
            cover_art: None,
            cover_texture: None,
            playback_state: PlaybackState::Stopped,
            position: Duration::ZERO,
            length: None,
            can_go_previous: false,
            can_go_next: false,
        };
        let bar_button = model.bar_button.widget();
        let rich_main_button = &model.rich_main_button;
        let widgets = view_output!();

        ComponentParts { model, widgets }
    }

    fn update(&mut self, msg: Self::Input, sender: ComponentSender<Self>, _root: &Self::Root) {
        let config = &self.config.config().modules.media;

        match msg {
            MediaMsg::LeftClick => {
                dropdowns::dispatch_click(&config.left_click.get(), &self.dropdowns, &self.bar_button);
            }
            MediaMsg::RightClick => {
                dropdowns::dispatch_click(&config.right_click.get(), &self.dropdowns, &self.bar_button);
            }
            MediaMsg::MiddleClick => {
                dropdowns::dispatch_click(&config.middle_click.get(), &self.dropdowns, &self.bar_button);
            }
            MediaMsg::ScrollUp => {
                dropdowns::dispatch_click(&config.scroll_up.get(), &self.dropdowns, &self.bar_button);
            }
            MediaMsg::ScrollDown => {
                dropdowns::dispatch_click(&config.scroll_down.get(), &self.dropdowns, &self.bar_button);
            }
            MediaMsg::RichMainClicked => {
                dropdowns::dispatch_click_widget(
                    &config.left_click.get(),
                    &self.dropdowns,
                    &self.rich_main_button,
                );
            }
            MediaMsg::PreviousClicked => {
                self.fire_player_command(
                    &sender,
                    |player| async move { player.previous().await },
                    "previous track failed",
                );
            }
            MediaMsg::PlayPauseClicked => {
                self.fire_player_command(
                    &sender,
                    |player| async move { player.play_pause().await },
                    "play/pause failed",
                );
            }
            MediaMsg::NextClicked => {
                self.fire_player_command(
                    &sender,
                    |player| async move { player.next().await },
                    "next track failed",
                );
            }
        }
    }

    fn update_cmd(&mut self, msg: MediaCmd, sender: ComponentSender<Self>, root: &Self::Root) {
        let config = Arc::clone(&self.config);
        let config_guard = config.config();
        let media_config = &config_guard.modules.media;

        match msg {
            MediaCmd::PlayerChanged(player) => {
                let use_disc =
                    player.is_some() && media_config.icon_type.get() == MediaIconType::SpinningDisc;
                Self::update_disc_mode(root, use_disc);

                if let Some(player) = player {
                    self.refresh_from_player(media_config, &player);
                    Self::update_spinning_state(root, self.playback_state);

                    let token = self.active_player_watcher_token.reset();
                    watchers::spawn_player_watchers(&sender, &player, token);
                } else {
                    self.clear_player(media_config);
                    Self::update_spinning_state(root, PlaybackState::Stopped);
                }
            }
            MediaCmd::MetadataChanged => {
                if let Some(player) = self.media.active_player() {
                    self.refresh_metadata(media_config, &player);
                }
            }
            MediaCmd::PlaybackStateChanged => {
                if let Some(player) = self.media.active_player() {
                    self.playback_state = player.playback_state.get();
                    let label = helpers::build_label(media_config, &player);
                    self.label = label.clone();
                    self.bar_button.emit(BarButtonInput::SetLabel(label));
                    self.sync_visibility();
                    Self::update_spinning_state(root, self.playback_state);
                }
            }
            MediaCmd::CapabilitiesChanged => {
                if let Some(player) = self.media.active_player() {
                    self.can_go_previous = player.can_go_previous.get();
                    self.can_go_next = player.can_go_next.get();
                }
            }
            MediaCmd::PositionChanged(position) => {
                self.position = position;
            }
            MediaCmd::UpdateIcon(icon) => {
                self.icon_name = icon.clone();
                self.bar_button.emit(BarButtonInput::SetIcon(icon));
            }
            MediaCmd::IconTypeChanged => {
                let use_disc = self.media.active_player().is_some()
                    && media_config.icon_type.get() == MediaIconType::SpinningDisc;
                Self::update_disc_mode(root, use_disc);

                if let Some(player) = self.media.active_player() {
                    let icon = helpers::build_icon(media_config, &player);
                    self.icon_name = icon.clone();
                    self.bar_button.emit(BarButtonInput::SetIcon(icon));

                    self.playback_state = player.playback_state.get();
                    Self::update_spinning_state(root, self.playback_state);
                }
            }
            MediaCmd::DisplayConfigChanged => {
                self.sync_display_config(media_config);
                if let Some(player) = self.media.active_player() {
                    self.refresh_metadata(media_config, &player);
                }
            }
            MediaCmd::Noop => {}
        }
    }
}
