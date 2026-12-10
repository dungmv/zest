use std::path::PathBuf;

use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::{Disableable as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{div, px, App, Entity, IntoElement, ParentElement, Styled};
use zest_core::git::{configure_git, validate_git_executable, GitEnvironment, GitInstallation};

use crate::settings::{git_discovery::GitDiscovery, queue_settings_change, AppPreferences};
use crate::state::GitState;
use crate::theme::theme;

struct GitSettingsBusy;
impl gpui_kit::Global for GitSettingsBusy {}

pub(super) fn render_git_tab(git: &Entity<GitState>, cx: &App) -> impl IntoElement {
    let t = theme();
    let environment = AppPreferences::read(cx).git_environment;
    let search = cx.try_global::<GitDiscovery>();
    let searching = search.is_none_or(GitDiscovery::is_searching);
    let active = search.and_then(|search| search.result.active.clone());
    let installations = search
        .map(|search| search.result.installations.clone())
        .unwrap_or_default();
    let error = search.and_then(|search| search.result.error.clone());
    let busy = cx.try_global::<GitSettingsBusy>().is_some();
    let menu_git = git.clone();
    let environment_git = git.clone();

    let label = if searching {
        "Finding Git…".to_owned()
    } else {
        active.as_deref().map_or_else(
            || "Git unavailable".to_owned(),
            |path| path.display().to_string(),
        )
    };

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
        .child(setting_row(
            "Git executable",
            dropdown("git-executable-menu", label, busy || searching).dropdown_menu(
                move |menu, _, _| {
                    let mut menu = menu.max_w(px(460.)).scrollable(true);
                    for installation in &installations {
                        let path = installation.path.clone();
                        let git = menu_git.clone();
                        menu = menu.item(
                            PopupMenuItem::new(installation_label(installation))
                                .checked(active.as_ref() == Some(&path))
                                .on_click(move |_, _, cx| {
                                    apply(environment, Some(path.clone()), git.clone(), cx);
                                }),
                        );
                    }
                    if !installations.is_empty() {
                        menu = menu.separator();
                    }
                    let git = menu_git.clone();
                    menu.item(
                        PopupMenuItem::new("Custom path…").on_click(move |_, _, cx| {
                            browse(git.clone(), cx);
                        }),
                    )
                },
            ),
        ))
        .child(setting_row(
            "Environment",
            dropdown(
                "git-environment-menu",
                environment_label(environment).to_owned(),
                busy,
            )
            .dropdown_menu(move |mut menu, _, _| {
                let environments = [
                    GitEnvironment::SystemAndHomebrew,
                    GitEnvironment::SystemPath,
                    GitEnvironment::Homebrew,
                    GitEnvironment::Zsh,
                ];
                for source in environments {
                    if cfg!(windows)
                        && matches!(source, GitEnvironment::Homebrew | GitEnvironment::Zsh)
                    {
                        continue;
                    }
                    let git = environment_git.clone();
                    let checked = source == environment;
                    menu = menu.item(
                        PopupMenuItem::new(environment_label(source))
                            .checked(checked)
                            .on_click(move |_, _, cx| {
                                if !checked {
                                    apply(source, None, git.clone(), cx);
                                }
                            }),
                    );
                }
                menu
            }),
        ))
        .when_some(error.filter(|_| !searching), |card, error| {
            card.child(div().text_xs().text_color(t.text_muted).child(error))
        })
}

fn setting_row(label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(12.))
        .child(div().w(px(100.)).flex_shrink_0().text_sm().child(label))
        .child(div().min_w_0().flex_1().child(control))
}

fn dropdown(id: &'static str, label: String, disabled: bool) -> Button {
    Button::new(id)
        .outline()
        .w_full()
        .justify_between()
        .gap(px(8.))
        .disabled(disabled)
        .child(div().min_w_0().truncate().child(label))
        .child(
            Icon::new(IconName::ChevronDown)
                .size(px(14.))
                .text_color(theme().text_muted),
        )
}

fn environment_label(environment: GitEnvironment) -> &'static str {
    match environment {
        GitEnvironment::SystemAndHomebrew => "System PATH + Homebrew",
        GitEnvironment::SystemPath => "System PATH",
        GitEnvironment::Homebrew => "Homebrew",
        GitEnvironment::Zsh => "Zsh login shell (/bin/zsh)",
    }
}

fn installation_label(installation: &GitInstallation) -> String {
    format!("{}   {}", installation.version, installation.path.display())
}

fn browse(git: Entity<GitState>, cx: &mut App) {
    if cx.try_global::<GitSettingsBusy>().is_some() {
        return;
    }
    cx.set_global(GitSettingsBusy);
    cx.refresh_windows();

    cx.spawn(async move |cx| {
        let file = rfd::AsyncFileDialog::new()
            .set_title("Choose Git executable")
            .pick_file()
            .await;
        cx.update(|cx| {
            cx.remove_global::<GitSettingsBusy>();
            if let Some(file) = file {
                let environment = AppPreferences::read(cx).git_environment;
                apply(environment, Some(file.path().to_path_buf()), git, cx);
            } else {
                cx.refresh_windows();
            }
        });
    })
    .detach();
}

fn apply(environment: GitEnvironment, path: Option<PathBuf>, git: Entity<GitState>, cx: &mut App) {
    if cx.try_global::<GitSettingsBusy>().is_some() {
        return;
    }
    cx.set_global(GitSettingsBusy);
    cx.refresh_windows();

    cx.spawn(async move |cx| {
        let candidate = path.clone();
        let validation = cx
            .background_executor()
            .spawn(async move { candidate.as_deref().map_or(Ok(()), validate_git_executable) })
            .await;
        let result = match validation {
            Ok(()) => {
                let saved_path = path.clone();
                let save = cx.update(|cx| {
                    queue_settings_change(cx, move |settings| {
                        settings.git_executable = saved_path;
                        settings.git_environment = environment;
                    })
                });
                save.await
            }
            Err(error) => Err(error.into()),
        };

        cx.update(|cx| {
            cx.remove_global::<GitSettingsBusy>();
            match result {
                Ok(()) => {
                    configure_git(environment, path.clone());
                    AppPreferences::change(cx, |preferences| {
                        preferences.git_executable = path;
                        preferences.git_environment = environment;
                    });
                    GitDiscovery::refresh(cx);
                    git.update(cx, |git, cx| {
                        git.operation.clear_error();
                        git.refresh_all(cx);
                    });
                }
                Err(error) => {
                    crate::notify::error("Could not save Git settings", error.to_string(), cx);
                    cx.refresh_windows();
                }
            }
        });
    })
    .detach();
}
