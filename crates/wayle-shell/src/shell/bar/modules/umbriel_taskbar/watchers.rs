//! Background watchers: Umbriel IPC snapshots + config-property changes.

use std::sync::Arc;

use futures::StreamExt;
use relm4::ComponentSender;
use tokio::sync::mpsc;
use wayle_config::{
    ConfigProperty, SubscribeChanges,
    schemas::{
        modules::UmbrielTaskbarConfig,
        styling::{ScaleFactor, ThemeProvider},
    },
};
use wayle_widgets::prelude::BarSettings;

use super::{UmbrielTaskbar, messages::UmbrielTaskbarCmd};
use crate::services::UmbrielService;

pub(super) fn spawn_watchers(
    sender: &ComponentSender<UmbrielTaskbar>,
    config: &UmbrielTaskbarConfig,
    umbriel: Arc<UmbrielService>,
    theme_provider: ConfigProperty<ThemeProvider>,
    bar_scale: ConfigProperty<ScaleFactor>,
    settings: &BarSettings,
) {
    spawn_umbriel_events(sender, umbriel);
    spawn_config_watcher(sender, config, theme_provider, bar_scale, settings);
}

fn spawn_umbriel_events(sender: &ComponentSender<UmbrielTaskbar>, umbriel: Arc<UmbrielService>) {
    sender.command(move |out, shutdown| watch_umbriel_events(umbriel.clone(), out, shutdown));
}

async fn watch_umbriel_events(
    umbriel: Arc<UmbrielService>,
    out: relm4::Sender<UmbrielTaskbarCmd>,
    shutdown: relm4::ShutdownReceiver,
) {
    let mut workspaces = umbriel.watch_workspaces();
    let mut windows = umbriel.watch_windows();
    let shutdown_fut = shutdown.wait();
    tokio::pin!(shutdown_fut);

    loop {
        tokio::select! {
            () = &mut shutdown_fut => return,
            event = workspaces.next() => {
                if event.is_none() {
                    return;
                }
                let _ = out.send(UmbrielTaskbarCmd::StateChanged);
            }
            event = windows.next() => {
                if event.is_none() {
                    return;
                }
                let _ = out.send(UmbrielTaskbarCmd::StateChanged);
            }
        }
    }
}

fn spawn_config_watcher(
    sender: &ComponentSender<UmbrielTaskbar>,
    config: &UmbrielTaskbarConfig,
    theme_provider: ConfigProperty<ThemeProvider>,
    bar_scale: ConfigProperty<ScaleFactor>,
    settings: &BarSettings,
) {
    let (tx, rx) = mpsc::unbounded_channel();

    config.subscribe_changes(tx.clone());
    theme_provider.subscribe_changes(tx.clone());
    bar_scale.subscribe_changes(tx.clone());
    settings.border_width.subscribe_changes(tx.clone());
    settings.border_location.subscribe_changes(tx.clone());
    settings.is_vertical.subscribe_changes(tx);

    sender.command(move |out, shutdown| watch_config_changes(rx, out, shutdown));
}

async fn watch_config_changes(
    mut rx: mpsc::UnboundedReceiver<()>,
    out: relm4::Sender<UmbrielTaskbarCmd>,
    shutdown: relm4::ShutdownReceiver,
) {
    let shutdown_fut = shutdown.wait();
    tokio::pin!(shutdown_fut);

    loop {
        tokio::select! {
            () = &mut shutdown_fut => return,
            received = rx.recv() => {
                if received.is_none() {
                    return;
                }
                while rx.try_recv().is_ok() {}
                let _ = out.send(UmbrielTaskbarCmd::ConfigChanged);
            }
        }
    }
}
