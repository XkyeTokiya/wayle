//! Umbriel implementation of [`FocusedWindowSource`].

use std::sync::Arc;

use futures::{StreamExt, stream::BoxStream};

use super::{FocusedWindow, FocusedWindowSource};
use crate::services::umbriel::{UmbrielService, UmbrielWindow};

pub(crate) struct UmbrielFocusedWindowSource {
    service: Arc<UmbrielService>,
}

impl UmbrielFocusedWindowSource {
    pub(crate) fn new(service: Arc<UmbrielService>) -> Self {
        Self { service }
    }
}

impl FocusedWindowSource for UmbrielFocusedWindowSource {
    fn snapshot(&self) -> Option<FocusedWindow> {
        self.service.focused_window().map(focused_window_from)
    }

    fn changes(&self) -> BoxStream<'static, Option<FocusedWindow>> {
        let updates = self
            .service
            .watch_focused_window()
            .map(|window| window.map(focused_window_from));
        Box::pin(updates)
    }
}

fn focused_window_from(window: UmbrielWindow) -> FocusedWindow {
    FocusedWindow {
        title: window.title,
        app_id: window.app_id,
    }
}
