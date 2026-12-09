use crate::state::ModalState;
use gpui_kit::component::button::Button;
use gpui_kit::component::notification::{Notification, NotificationType};
use gpui_kit::{App, Entity};

// A check already in progress can be promoted to the more visible source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum UpdateCheckSource {
    About,
    Startup,
    Titlebar,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Checking(UpdateCheckSource),
    UpToDate {
        checked_version: String,
    },
    UpdateAvailable {
        current_version: String,
        latest_version: String,
        release_url: String,
        release_name: Option<String>,
    },
    Error(String),
}

impl gpui_kit::Global for UpdateStatus {}

impl UpdateStatus {
    pub(crate) fn read(cx: &App) -> &Self {
        cx.try_global().unwrap_or(&Self::Idle)
    }
}

/// Coordinates update checks and refreshes the UI after completion.
pub struct UpdateService {
    state: Entity<ModalState>,
}

impl UpdateService {
    pub fn new(state: Entity<ModalState>) -> Self {
        Self { state }
    }

    /// Checks for a release and announces a newer version in the main window.
    pub fn check_on_startup(&self, cx: &mut App) {
        self.check(cx, UpdateCheckSource::Startup);
    }

    /// Checks for a release and reports whether a newer version is available.
    pub fn check_from_titlebar(&self, cx: &mut App) {
        self.check(cx, UpdateCheckSource::Titlebar);
    }

    /// Checks for a release and updates the status shown by the calling dialog.
    pub fn check_for_updates(&self, cx: &mut App) {
        self.check(cx, UpdateCheckSource::About);
    }

    fn check(&self, cx: &mut App, source: UpdateCheckSource) {
        if let UpdateStatus::Checking(active_source) = *UpdateStatus::read(cx) {
            if source > active_source {
                cx.set_global(UpdateStatus::Checking(source));
            }
            return;
        }
        self.state.update(cx, |_, cx| {
            cx.set_global(UpdateStatus::Checking(source));
            cx.notify();
        });

        let current_version = crate::version::APP_VERSION;
        let state = self.state.clone();
        let (tx, rx) = tokio::sync::oneshot::channel();

        crate::services::global_tokio_runtime().spawn(async move {
            let res =
                zest_core::updater::check_github_release("dungmv", "zest", current_version).await;
            let _ = tx.send(res);
        });

        cx.spawn(async move |cx| {
            let result = rx
                .await
                .unwrap_or_else(|_| Err("Background update task was cancelled".to_string()));

            state.update(cx, |_, cx| {
                let UpdateStatus::Checking(source) = *UpdateStatus::read(cx) else {
                    return;
                };
                let status = match result {
                    Ok(zest_core::updater::UpdateCheckResult::UpToDate { current_version }) => {
                        if source == UpdateCheckSource::Titlebar {
                            crate::notify::success(
                                "Zest Is Up to Date",
                                format!("You're running Zest v{current_version}."),
                                cx,
                            );
                        }
                        UpdateStatus::UpToDate {
                            checked_version: current_version,
                        }
                    }
                    Ok(zest_core::updater::UpdateCheckResult::UpdateAvailable {
                        current_version,
                        latest_version,
                        release_url,
                        release_name,
                    }) => {
                        if source != UpdateCheckSource::About {
                            announce_update(&latest_version, release_url.clone(), cx);
                        }
                        UpdateStatus::UpdateAvailable {
                            current_version,
                            latest_version,
                            release_url,
                            release_name,
                        }
                    }
                    Err(err) => UpdateStatus::Error(err),
                };
                cx.set_global(status);
                cx.notify();
            });
        })
        .detach();
    }
}

fn announce_update(version: &str, release_url: String, cx: &mut App) {
    let notification = Notification::new()
        .with_type(NotificationType::Info)
        .title("Zest Update Available")
        .message(format!("Zest {version} is available."))
        .action(move |_, _, _| {
            let release_url = release_url.clone();
            Button::new("view-zest-release")
                .label("View Release")
                .on_click(move |_, _, cx| cx.open_url(&release_url))
        });
    crate::notify::push(notification, cx);
}
