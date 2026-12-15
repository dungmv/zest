//! Native application menu (macOS menubar).
//!
//! Builds the standard "Zest" application menu (About, Settings, Services,
//! Hide/Show, Quit) like native macOS apps. Menu actions are registered as
//! global (app-level) handlers so they work even when no element inside the
//! window holds focus.

use crate::app::{HideApp, HideOtherApps, OpenAbout, OpenSettings, Quit, ShowAllApps};
use crate::state::ModalKind;
use gpui_kit::*;
use std::rc::Rc;

const APP_NAME: &str = "Zest";

pub type OpenModalFn = Rc<dyn Fn(ModalKind, &mut App)>;

/// Registers menu keybindings, global action handlers, and installs the
/// application menu bar.
pub fn init_app_menu(open_modal: OpenModalFn, cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-h", HideApp, None),
        KeyBinding::new("alt-cmd-h", HideOtherApps, None),
    ]);

    cx.on_action({
        let open_modal = open_modal.clone();
        move |_: &OpenAbout, cx| open_modal(ModalKind::About, cx)
    });
    cx.on_action(move |_: &OpenSettings, cx| open_modal(ModalKind::Settings, cx));
    cx.on_action(|_: &HideApp, cx| cx.hide());
    cx.on_action(|_: &HideOtherApps, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAllApps, cx| cx.unhide_other_apps());
    cx.on_action(|_: &Quit, cx| cx.quit());

    cx.set_menus([Menu::new(APP_NAME).items([
        MenuItem::action(format!("About {APP_NAME}"), OpenAbout),
        MenuItem::separator(),
        MenuItem::action("Settings…", OpenSettings),
        MenuItem::separator(),
        MenuItem::os_submenu("Services", SystemMenuType::Services),
        MenuItem::separator(),
        MenuItem::action(format!("Hide {APP_NAME}"), HideApp),
        MenuItem::action("Hide Others", HideOtherApps),
        MenuItem::action("Show All", ShowAllApps),
        MenuItem::separator(),
        MenuItem::action(format!("Quit {APP_NAME}"), Quit),
    ])]);
}
