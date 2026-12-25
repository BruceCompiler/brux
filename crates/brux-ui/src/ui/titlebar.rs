use gpui::{Window, prelude::*, px, rgb, svg, div, WindowControlArea};

use crate::theme;

fn control_icon(path: &'static str) -> impl IntoElement {
    svg()
        .path(path)
        .size(px(14.0))
        .text_color(rgb(theme::TEXT))
}

fn logo_layer(path: &'static str, color: u32) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size(px(18.0))
        .child(svg().path(path).size(px(18.0)).text_color(rgb(color)))
}

fn render_logo() -> impl IntoElement {
    div()
        .relative()
        .size(px(18.0))
        .child(logo_layer("icons/logo-left.svg", theme::PINK))
        .child(logo_layer("icons/logo-right.svg", theme::CYAN))
        .child(logo_layer("icons/logo-bar.svg", theme::ORANGE))
}


pub fn render_titlebar(window: &Window) -> impl IntoElement {
    let max_icon = if window.is_maximized() {
        "icons/restore.svg"
    } else {
        "icons/max.svg"
    };

    div()
        .flex()
        .flex_row()
        .items_center()
        .w_full()
        .h(px(36.0))
        .bg(rgb(theme::BG_TITLEBAR))
        .border_b_1()
        // children elements: left drag area 
        .child(
            div()
                .flex()
                .flex_1()
                .items_center()
                .h_full()
                .px(px(14.0))
                .text_sm()      
                .text_color(rgb(theme::TEXT))
                .window_control_area(WindowControlArea::Drag)
                .child(render_logo())
                .child("Brux")
        )
        .child(
            div()
                .flex()
                .flex_row()
                .h_full()
                .child(
                    div()
                        .id("win-min")   
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(44.0))
                        .h_full()
                        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                        .on_click(|_, window, _| window.minimize_window())
                        .child(control_icon("icons/min.svg"))
                )
                .child(
                    div()
                        .id("win-max")   
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(44.0))
                        .h_full()
                        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                        .window_control_area(WindowControlArea::Max)
                        .child(control_icon(max_icon))
                )
                .child(
                    div()
                        .id("win-close")   
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(44.0))
                        .h_full()
                        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
                        .on_click(|_, _, cx| cx.quit())
                        .child(control_icon("icons/close.svg"))
                )


        )
}
