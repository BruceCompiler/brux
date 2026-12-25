
use gpui::{Context, px, div, Window, rgb, prelude::*};

use crate::theme;
use crate::ui::sidebar::{self, NavItem};
use crate::ui::titlebar;

#[derive(Default)]
pub struct BruxApp{
    pub active_nav: NavItem
}

impl Render for BruxApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {

        let active = self.active_nav;
        let placeholder = format!("brux-ui :: {}", active.label().to_lowercase());

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(theme::BG_BASE))
            // Fixed top titlebar 
            .child(titlebar::render_titlebar(window))
            // Body: Fixed left rail + flexible main content 
            .child(
                div() 
                    .flex()
                    .flex_row()
                    .flex_1()
                    .w_full()
                    .min_h_0()
                    .child(sidebar::render_sidebar(active, cx))
                    .child(
                        div() 
                            .flex()
                            .flex_1()
                            .items_center()
                            .justify_center()
                            .h_full()
                            .min_w_0()
                            .child(
                                div()
                                    .p(px(24.0))
                                    .border_1()
                                    .border_color(rgb(theme::CYAN))
                                    .text_color(rgb(theme::TEXT))
                                    .child(placeholder)
                            )
                    )
            )
    }
}
