use crate::settings::AppPreferences;
use crate::state::{ModalState, RequestSessionState};
use crate::theme::{theme, ThemePreference};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::Icon;
use gpui_kit::{div, px, App, AppContext as _, Entity, IntoElement, ParentElement, Styled, Window};

pub fn render_general_tab(
    modal_state: &Entity<ModalState>,
    session: &Entity<RequestSessionState>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let t = theme();
    let cur_pref = crate::settings::AppPreferences::read(cx).theme;
    let is_vertical_split = crate::settings::AppPreferences::read(cx).split_layout_vertical;

    let modal_clone = modal_state.clone();

    let (theme_icon, theme_label) = match cur_pref {
        ThemePreference::System => (IconName::Monitor, "System (Follow OS)"),
        ThemePreference::Dark => (IconName::Moon, "Dark"),
        ThemePreference::Light => (IconName::Sun, "Light"),
    };

    let (layout_icon, layout_label) = if is_vertical_split {
        (IconName::PanelBottom, "Vertical Split")
    } else {
        (IconName::PanelRight, "Horizontal Split")
    };

    let tab = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(20.))
        // Section: Appearance & Layout
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(t.text_secondary)
                        .child("APPEARANCE & LAYOUT"),
                )
                // Row 1: Theme Mode Dropdown
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .p(px(12.))
                        .rounded(px(6.))
                        .bg(t.bg_app)
                        .border_1()
                        .border_color(t.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(16.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(t.text_primary)
                                        .child("Theme Mode"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.text_muted)
                                        .child("Follow macOS system appearance or stay in Dark / Light mode."),
                                ),
                        )
                        .child({
                            let modal_theme = modal_clone.clone();
                            div().flex_shrink_0().child(
                                Button::new("btn-theme-mode-dropdown")
                                    .secondary()
                                    .compact()
                                    .px(px(10.))
                                    .py(px(4.))
                                    .h(px(28.))
                                    .rounded(px(5.))
                                    .child(
                                        Icon::new(theme_icon)
                                            .size(px(13.))
                                            .text_color(t.text_secondary),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                                            .text_color(t.text_primary)
                                            .child(theme_label),
                                    )
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(12.))
                                            .text_color(t.text_muted),
                                    )
                                    .dropdown_menu(move |menu, _window, _cx| {
                                        let m_sys = modal_theme.clone();
                                        let m_dark = modal_theme.clone();
                                        let m_light = modal_theme.clone();
                                        menu.item(
                                            PopupMenuItem::new("System (Follow OS)")
                                                .icon(IconName::Monitor)
                                                .checked(cur_pref == ThemePreference::System)
                                                .on_click(move |_, _, cx| {
                                                    m_sys.update(cx, |st, cx| {
                                                        st.set_theme_preference(
                                                            ThemePreference::System,
                                                            cx,
                                                        );
                                                    });
                                                }),
                                        )
                                        .item(
                                            PopupMenuItem::new("Dark")
                                                .icon(IconName::Moon)
                                                .checked(cur_pref == ThemePreference::Dark)
                                                .on_click(move |_, _, cx| {
                                                    m_dark.update(cx, |st, cx| {
                                                        st.set_theme_preference(
                                                            ThemePreference::Dark,
                                                            cx,
                                                        );
                                                    });
                                                }),
                                        )
                                        .item(
                                            PopupMenuItem::new("Light")
                                                .icon(IconName::Sun)
                                                .checked(cur_pref == ThemePreference::Light)
                                                .on_click(move |_, _, cx| {
                                                    m_light.update(cx, |st, cx| {
                                                        st.set_theme_preference(
                                                            ThemePreference::Light,
                                                            cx,
                                                        );
                                                    });
                                                }),
                                        )
                                    }),
                            )
                        }),
                )
                // Row 2: Split Layout Dropdown
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .p(px(12.))
                        .rounded(px(6.))
                        .bg(t.bg_app)
                        .border_1()
                        .border_color(t.border)
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(16.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(t.text_primary)
                                        .child("Editor & Inspector Layout"),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(t.text_muted)
                                        .child("Split the Request Composer and Response Inspector panes horizontally or vertically."),
                                ),
                        )
                        .child({
                            let modal_layout = modal_clone;
                            div().flex_shrink_0().child(
                                Button::new("btn-layout-split-dropdown")
                                    .secondary()
                                    .compact()
                                    .px(px(10.))
                                    .py(px(4.))
                                    .h(px(28.))
                                    .rounded(px(5.))
                                    .child(
                                        Icon::new(layout_icon)
                                            .size(px(13.))
                                            .text_color(t.text_secondary),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(gpui_kit::FontWeight::MEDIUM)
                                            .text_color(t.text_primary)
                                            .child(layout_label),
                                    )
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .size(px(12.))
                                            .text_color(t.text_muted),
                                    )
                                    .dropdown_menu(move |menu, _window, _cx| {
                                        let m_horiz = modal_layout.clone();
                                        let m_vert = modal_layout.clone();
                                        menu.item(
                                            PopupMenuItem::new("Horizontal Split (Left / Right)")
                                                .icon(IconName::PanelRight)
                                                .checked(!is_vertical_split)
                                                .on_click(move |_, _, cx| {
                                                    m_horiz.update(cx, |_, cx| {
                                                        crate::settings::AppPreferences::change(cx, |pref| pref.split_layout_vertical = false);
                                                    });
                                                }),
                                        )
                                        .item(
                                            PopupMenuItem::new("Vertical Split (Top / Bottom)")
                                                .icon(IconName::PanelBottom)
                                                .checked(is_vertical_split)
                                                .on_click(move |_, _, cx| {
                                                    m_vert.update(cx, |_, cx| {
                                                        crate::settings::AppPreferences::change(cx, |pref| pref.split_layout_vertical = true);
                                                    });
                                                }),
                                        )
                                    }),
                            )
                        }),
                ),
        )
        .child(render_recent_request_limit(session, window, cx));
    #[cfg(target_os = "macos")]
    let tab = tab.child(command_line_setting());
    tab
}

#[cfg(target_os = "macos")]
fn command_line_setting() -> impl IntoElement {
    let t = theme();
    div()
        .w_full()
        .p(px(12.))
        .rounded(px(6.))
        .bg(t.bg_app)
        .border_1()
        .border_color(t.border)
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .text_xs()
                .text_color(t.text_muted)
                .child("Run “zest .” in Terminal to open the current folder as a workspace."),
        )
        .child(
            div().child(
                Button::new("install-zest-command")
                    .secondary()
                    .compact()
                    .h(px(28.))
                    .child("Install 'zest' command in PATH")
                    .on_click(|_, _, cx| install_command(cx)),
            ),
        )
}

#[cfg(target_os = "macos")]
fn install_command(cx: &mut App) {
    use crate::platform::command_line::Installation;
    use rfd::{AsyncMessageDialog, MessageButtons, MessageDialogResult};

    struct Installing;
    impl gpui_kit::Global for Installing {}
    if cx.try_global::<Installing>().is_some() {
        return;
    }
    cx.set_global(Installing);
    cx.spawn(async move |cx| {
        let result = async {
            let plan = cx
                .background_executor()
                .spawn(async { Installation::detect() })
                .await?;
            let answer = AsyncMessageDialog::new()
                .set_title("Install 'zest' command in PATH?")
                .set_description(plan.description())
                .set_buttons(MessageButtons::OkCancel)
                .show()
                .await;
            if answer != MessageDialogResult::Ok {
                return Ok(false);
            }
            cx.background_executor()
                .spawn(async move { plan.install() })
                .await?;
            Ok::<_, anyhow::Error>(true)
        }
        .await;
        cx.update(|cx| {
            cx.remove_global::<Installing>();
            match result {
                Ok(true) => crate::notify::success(
                    "Command Installed",
                    "Open a new terminal and run zest .",
                    cx,
                ),
                Ok(false) => {}
                Err(error) => {
                    crate::notify::error("Could Not Install Command", format!("{error:#}"), cx)
                }
            }
        });
    })
    .detach();
}

fn render_recent_request_limit(
    session: &Entity<RequestSessionState>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let t = theme();
    let holder = window.use_keyed_state("recent-request-limit", cx, |window, cx| {
        let limit = AppPreferences::read(cx).recent_request_limit;
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(limit.to_string())
                .validate(|value, _| value.is_empty() || value.parse::<usize>().is_ok())
        });
        let session = session.clone();
        let subscription = cx.subscribe_in(&input, window, move |_, input, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                let current = AppPreferences::read(cx).recent_request_limit;
                let value = input.read(cx).value();
                let limit = value.parse::<usize>().unwrap_or(current);
                if limit != current {
                    AppPreferences::set_recent_request_limit(cx, limit);
                    session.update(cx, |session, _| session.trim_recent_requests(limit));
                }
                let normalized = limit.to_string();
                if value.as_str() != normalized {
                    input.update(cx, |input, cx| input.set_value(normalized, window, cx));
                }
            }
        });
        (input, subscription)
    });

    div()
        .w_full()
        .min_w_0()
        .p(px(12.))
        .rounded(px(6.))
        .bg(t.bg_app)
        .border_1()
        .border_color(t.border)
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(t.text_primary)
                        .child("Recent Requests Limit"),
                )
                .child(div().text_xs().text_color(t.text_muted).child(
                    "Number of recent requests in the Command Palette. Set to 0 to disable.",
                )),
        )
        .child(
            div()
                .w(px(80.))
                .flex_shrink_0()
                .child(Input::new(&holder.read(cx).0)),
        )
}
