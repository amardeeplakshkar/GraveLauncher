//! Minecraft: Pocket Edition (Bedrock, Android build) page.
//!
//! UI scaffold mirroring the Java instances page. The runtime is not wired up yet:
//! see docs/POCKET_EDITION.md for the planned mcpelauncher integration.

use gpui::{prelude::*, *};
use gpui_component::{
    ActiveTheme as _, Icon, WindowExt, button::{Button, ButtonVariants}, h_flex, notification::NotificationType, v_flex
};

use crate::{entity::DataEntities, icon::PandoraIcon, pages::page::Page};

pub struct PocketEditionPage {}

impl PocketEditionPage {
    pub fn new(_data: &DataEntities, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Page for PocketEditionPage {
    fn controls(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let create_instance = Button::new("create_pocket_edition_instance")
            .success()
            .icon(PandoraIcon::Plus)
            .label(t::instance::create())
            .on_click(cx.listener(|_, _, window, cx| {
                window.push_notification((NotificationType::Info, t::pocket_edition::coming_soon()), cx);
            }));

        h_flex().gap_3().child(create_instance)
    }

    fn scrollable(&self, _cx: &App) -> bool {
        true
    }
}

impl Render for PocketEditionPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .p_4()
            .gap_2()
            .items_center()
            .justify_center()
            .child(Icon::new(PandoraIcon::Smartphone).size_8().min_w_8().min_h_8())
            .child(div().text_lg().child(t::pocket_edition::no_instances()))
            .child(div().text_color(cx.theme().muted_foreground).child(t::pocket_edition::description()))
    }
}
