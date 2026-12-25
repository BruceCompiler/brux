use gpui::{Context, svg, px, rgb, div, prelude::*};

use crate::{app::BruxApp, theme};


#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavItem {
    #[default]
    Hosts,
    Sftp,
    Vault,
    Settings
}

impl NavItem {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hosts => "Hosts",
            Self::Sftp => "Sftp",
            Self::Vault => "Vault",
            Self::Settings => "Settings"
        }
    }

    fn icon_path(self) -> &'static str {
        match self {
            Self::Sftp => "icons/sftp.svg",
            Self::Vault => "icons/vault.svg",
            Self::Settings => "icons/settings.svg",
            Self::Hosts => "icons/hosts.svg",
        }
    }
}


fn nav_button(
    id: &'static str,
    item: NavItem,
    active: NavItem,
    cx: &mut Context<BruxApp>
) -> impl IntoElement {
    let is_active = item == active;
    let indicator_color = if is_active {
        theme::PINK 
    } else {
        theme::BG_TITLEBAR
    };
    let bg_color = if is_active {
        theme::BG_BASE
    } else {
        theme::BG_TITLEBAR
    };
    let fg_color = if is_active {
        theme::TEXT
    } else {
        theme::ICON_MUTED
    };

    div()
        .id(id)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(4.0))
        .w_full()
        .h(px(56.0))
        .bg(rgb(bg_color))
        .border_l_2()
        .border_color(rgb(indicator_color))
        .text_xs()
        .text_color(rgb(fg_color))
        .cursor_pointer()
        .hover(|s| s.bg(rgb(theme::BG_HOVER)))
        .on_click(cx.listener(move | this, _, _, cx| {
            this.active_nav = item;
            cx.notify();
        }))
        .child(
            svg()
                .path(item.icon_path())
                .size(px(18.0))
                .text_color(rgb(fg_color))
        )
        .child(item.label())
}


pub fn render_sidebar(
    active: NavItem,
    cx: &mut Context<BruxApp>
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .w(px(68.0))
        .h_full()
        .bg(rgb(theme::BG_TITLEBAR))
        .border_r_1()
        .border_color(rgb(theme::BORDER))
        .child(
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(nav_button("nav-hosts", NavItem::Hosts, active, cx))
                .child(nav_button("nav-sftp", NavItem::Sftp, active, cx))
                .child(nav_button("nav-vault", NavItem::Vault, active, cx))
        )
        // Spacer that pins Settings to the bottom edge
        .child(div().flex_1())
        .child(nav_button("nav-settings", NavItem::Settings, active, cx))
}
