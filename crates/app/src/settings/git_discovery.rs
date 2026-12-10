use std::path::PathBuf;

use gpui_kit::{App, Global};
use zest_core::git::{discover_git_installations, GitEnvironment, GitInstallations};

use super::AppPreferences;

#[derive(Default)]
pub(crate) struct GitDiscovery {
    generation: u64,
    pending: Option<(GitEnvironment, Option<PathBuf>)>,
    pub result: GitInstallations,
}

impl Global for GitDiscovery {}

impl GitDiscovery {
    pub fn is_searching(&self) -> bool {
        self.pending.is_some()
    }

    pub fn refresh(cx: &mut App) {
        let preferences = AppPreferences::read(cx);
        let configured = (
            preferences.git_environment,
            preferences.git_executable.clone(),
        );
        if cx.try_global::<Self>().is_none() {
            cx.set_global(Self::default());
        }
        let search = cx.global_mut::<Self>();
        if search.pending.as_ref() == Some(&configured) {
            return;
        }
        search.pending = Some(configured);
        search.generation = search.generation.wrapping_add(1);
        let generation = search.generation;
        cx.refresh_windows();

        cx.spawn(async move |cx| {
            let result = cx
                .background_executor()
                .spawn(async move { discover_git_installations() })
                .await;
            cx.update(|cx| {
                let search = cx.global_mut::<Self>();
                if generation == search.generation {
                    search.result = result;
                    search.pending = None;
                    cx.refresh_windows();
                }
            });
        })
        .detach();
    }
}
