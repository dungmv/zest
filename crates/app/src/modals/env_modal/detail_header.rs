use super::EnvVarTable;
use crate::state::{EnvironmentState, PersistenceState};
use crate::theme::theme;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Input;
use gpui_kit::component::{Icon, Sizable as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{div, px, App, Div, Entity, ParentElement, Styled};
use zest_core::models::Environment;

pub(super) struct DetailHeaderProps {
    pub env_state: Entity<EnvironmentState>,
    pub persistence_state: Entity<PersistenceState>,
    pub selected_id: String,
    pub is_global_selected: bool,
    pub selected_custom_env: Option<Environment>,
    pub active_conflict: Option<String>,
    pub var_table: Entity<EnvVarTable>,
}

pub(super) fn render_detail_header(props: DetailHeaderProps, cx: &App) -> Div {
    let t = theme();
    let ws_clone = props.env_state;
    let per_clone = props.persistence_state;
    let selected_id = props.selected_id;
    let is_global_selected = props.is_global_selected;
    let selected_custom_env = props.selected_custom_env;
    let active_conflict = props.active_conflict;
    let var_table = props.var_table;
    let search_input = var_table.read(cx).search_input().clone();
    let has_environment = is_global_selected || selected_custom_env.is_some();

    let conflict_key = if is_global_selected {
        "globals".to_string()
    } else {
        selected_custom_env
            .as_ref()
            .map(|e| e.name.clone())
            .unwrap_or_else(|| selected_id.clone())
    };

    div()
        .flex()
        .flex_col()
        .when_some(active_conflict, |this, msg| {
            let per_rel = per_clone.clone();
            let per_keep = per_clone.clone();
            let env_rel = ws_clone.clone();
            let env_keep = ws_clone.clone();
            let key_rel = conflict_key.clone();
            let key_keep = conflict_key.clone();
            this.child(
                div()
                    .px(px(12.))
                    .py(px(6.))
                    .bg(gpui_kit::Hsla {
                        a: 0.15,
                        ..t.status_4xx
                    })
                    .border_b_1()
                    .border_color(t.status_4xx)
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .font_weight(gpui_kit::FontWeight::BOLD)
                                    .text_color(t.status_4xx)
                                    .child("! Conflict:"),
                            )
                            .child(div().text_color(t.text_primary).child(msg)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                Button::new("btn-env-conflict-reload")
                                    .primary()
                                    .small()
                                    .label("Reload")
                                    .on_click(move |_, _, cx| {
                                        per_rel.update(cx, |per, cx| {
                                            per.resolve_env_conflict_reload(
                                                &key_rel,
                                                env_rel.clone(),
                                                cx,
                                            );
                                        });
                                    }),
                            )
                            .child(
                                Button::new("btn-env-conflict-keep")
                                    .secondary()
                                    .small()
                                    .label("Keep mine")
                                    .on_click(move |_, _, cx| {
                                        per_keep.update(cx, |per, cx| {
                                            per.resolve_env_conflict_keep(
                                                &key_keep,
                                                env_keep.clone(),
                                                cx,
                                            );
                                        });
                                    }),
                            ),
                    ),
            )
        })
        .child(
            div()
                .h(px(54.))
                .px(px(16.))
                .border_b_1()
                .border_color(t.border)
                .bg(t.bg_card)
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .when(is_global_selected, |this| {
                            this.child(
                                div()
                                    .min_w(px(0.))
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(gpui_kit::FontWeight::BOLD)
                                            .text_color(t.text_primary)
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(4.))
                                                    .child(Icon::new(IconName::Globe).size(px(14.)))
                                                    .child("Global Variables"),
                                            ),
                                    )
                                    .child(
                                        div().text_xs().text_color(t.text_muted).child(
                                            "Shared across all requests. Active environment overrides matching keys.",
                                        ),
                                    ),
                            )
                        })
                        .when(!is_global_selected, |this| {
                            if let Some(custom) = &selected_custom_env {
                                this.child(
                                    div()
                                        .min_w(px(0.))
                                        .truncate()
                                        .text_sm()
                                        .font_weight(gpui_kit::FontWeight::BOLD)
                                        .text_color(t.text_primary)
                                        .child(custom.name.clone()),
                                )
                            } else {
                                this.child(div().text_sm().child("Select an environment"))
                            }
                        }),
                )
                .when(has_environment, |this| {
                    this.child(
                        div()
                            .flex()
                            .flex_shrink_0()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                Input::new(&search_input)
                                    .id("env-variable-search")
                                    .w(px(176.))
                                    .small()
                                    .focus_bordered(false)
                                    .cleanable(true)
                                    .prefix(Icon::new(IconName::Search).size(px(14.))),
                            )
                            .child(
                                Button::new("btn-detail-add-variable")
                                    .small()
                                    .icon(IconName::Plus)
                                    .accessibility_label("Add variable")
                                    .tooltip("Add variable")
                                    .on_click(move |_, window, cx| {
                                        var_table.update(cx, |table, cx| {
                                            table.add_variable(window, cx);
                                        });
                                    }),
                            ),
                    )
                }),
        )
}
