#![recursion_limit = "512"]
#![windows_subsystem = "windows"]

mod app;
mod cli;
mod components;
mod editor_scheme;
mod env;
mod modals;
mod notify;
mod platform;
pub mod services;
pub mod settings;
mod state;
mod theme;
pub mod version;

use app::*;
use gpui_kit::assets::AllAssets;
use gpui_kit::component::input::ShowCompletions;
use gpui_kit::*;
use platform::default_window_options;

/// Appends every panic message with a backtrace to a log file.
///
/// The default hook only prints to stderr, which users never see in a GUI
/// app, and a panic that aborts during reporting (or an `extern "system"`
/// unwind boundary) loses the message entirely — the process just dies with
/// `STATUS_STACK_BUFFER_OVERRUN`. Writing to a file from the hook preserves
/// the original panic site for crash reports.
fn install_panic_logger() {
    let log_path = std::env::temp_dir().join("zest-panic.log");
    std::panic::set_hook(Box::new(move |info| {
        let backtrace = std::backtrace::Backtrace::force_capture();
        let thread = std::thread::current();
        let thread_name = thread.name().unwrap_or("<unnamed>");
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .and_then(|mut file| {
                use std::io::Write as _;
                writeln!(file, "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━")
                    .and_then(|_| {
                        writeln!(
                            file,
                            "[{}] panic on thread '{}'",
                            unix_timestamp(),
                            thread_name
                        )
                    })
                    .and_then(|_| writeln!(file, "{}", info))
                    .and_then(|_| writeln!(file, "backtrace:\n{}", backtrace))
            });
    }));
}

/// Seconds since the Unix epoch; no chrono dependency needed for a log line.
fn unix_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn main() {
    install_panic_logger();

    #[cfg(target_os = "macos")]
    {
        // Suppress benign internal Apple InputMethodKit / TSM logs
        // (such as "ERROR: getApplicationProperty: called with invalid property")
        // emitted when typing with macOS Vietnamese Telex / CJK input methods.
        if std::env::var("OS_ACTIVITY_MODE").is_err() {
            std::env::set_var("OS_ACTIVITY_MODE", "disable");
        }
    }

    // Resolve relative paths before the platform event loop starts.
    let initial = match cli::startup() {
        Ok(cli::Launch::Restore) => None,
        Ok(cli::Launch::Open(workspace)) => Some(workspace),
        Ok(cli::Launch::Cancel) => return,
        Err(error) => {
            eprintln!("zest: {error:#}");
            #[cfg(windows)]
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Could Not Open Workspace")
                .set_description(format!("{error:#}"))
                .show();
            std::process::exit(1);
        }
    };
    let main_window = std::rc::Rc::new(std::cell::RefCell::new(MainWindow::Closed));
    let app = gpui_kit::application().with_assets(AllAssets);

    let reopen = main_window.clone();
    app.on_reopen(move |cx| {
        if cx.windows().is_empty() {
            open_main_window(&reopen, None, None, false, cx);
        }
        cx.activate(true);
    });

    app.run(move |cx| {
        gpui_kit::init(cx);

        let settings = settings::AppSettings::load();
        zest_core::git::configure_git(settings.git_environment, settings.git_executable.clone());
        cx.set_global(settings::AppPreferences::from_settings(&settings));
        let pref = theme::ThemePreference::from_str_opt(settings.theme.as_deref());
        let mode = theme::resolve_theme_mode(pref, cx.window_appearance());
        theme::set_theme(pref, mode);
        theme::sync_component_theme(mode, cx);

        // Register keyboard shortcuts
        cx.bind_keys([
            KeyBinding::new("ctrl-enter", SendRequest, None),
            KeyBinding::new("cmd-enter", SendRequest, None),
            // Manual completion popup in text editors (context-scoped so the
            // combo stays free outside editors).
            KeyBinding::new(
                "ctrl-space",
                ShowCompletions,
                Some("Input && mode == editor"),
            ),
            KeyBinding::new("ctrl-k", ToggleCommandPalette, None),
            KeyBinding::new("cmd-k", ToggleCommandPalette, None),
            KeyBinding::new("ctrl-b", ToggleSidebar, None),
            KeyBinding::new("cmd-b", ToggleSidebar, None),
            KeyBinding::new("ctrl-,", ToggleSettings, None),
            KeyBinding::new("cmd-,", ToggleSettings, None),
            KeyBinding::new("ctrl-shift-g", ToggleGitModal, None),
            KeyBinding::new("cmd-shift-g", ToggleGitModal, None),
            KeyBinding::new("ctrl-i", OpenImportModal, None),
            KeyBinding::new("cmd-i", OpenImportModal, None),
            KeyBinding::new("ctrl-[", NavigateBack, None),
            KeyBinding::new("cmd-[", NavigateBack, None),
            KeyBinding::new("ctrl-]", NavigateForward, None),
            KeyBinding::new("cmd-]", NavigateForward, None),
            KeyBinding::new("escape", DismissModal, None),
        ]);

        open_main_window(&main_window, None, initial, true, cx);
        platform::init_app_menu(
            std::rc::Rc::new(move |kind, cx| {
                open_main_window(&main_window, Some(kind), None, false, cx);
                cx.activate(true);
            }),
            cx,
        );
    });
}

enum MainWindow {
    Closed,
    Opening(Option<state::ModalKind>),
    Open(WeakEntity<state::ModalState>),
}

fn open_main_window(
    main_window: &std::rc::Rc<std::cell::RefCell<MainWindow>>,
    requested: Option<state::ModalKind>,
    initial: Option<services::workspace_io::PreparedWorkspace>,
    check_updates: bool,
    cx: &mut App,
) {
    // Dock and menu actions can arrive while the native window is still opening.
    let mut current = main_window.borrow_mut();
    match &mut *current {
        MainWindow::Opening(pending) => {
            if requested.is_some() {
                *pending = requested;
            }
            return;
        }
        MainWindow::Open(weak) => {
            if let Some(modal) = weak.upgrade() {
                drop(current);
                if let Some(kind) = requested {
                    modal.update(cx, |state, cx| state.open(kind, None, cx));
                }
                return;
            }
        }
        MainWindow::Closed => {}
    }
    *current = MainWindow::Opening(requested);
    drop(current);

    let main_window = main_window.clone();
    let opening = gpui_kit::open_window(default_window_options(cx), cx, move |window, cx| {
        cx.new(|cx| AppView::new(initial, window, cx))
    });
    cx.spawn(async move |cx| {
        let (_, view) = match opening.await {
            Ok(opened) => opened,
            Err(error) => {
                *main_window.borrow_mut() = MainWindow::Closed;
                eprintln!("Failed to open main window: {error}");
                return;
            }
        };
        cx.update(|cx| {
            let modal = view.read(cx).state.modal.clone();
            let previous = main_window.replace(MainWindow::Open(modal.downgrade()));
            if let MainWindow::Opening(Some(kind)) = previous {
                modal.update(cx, |state, cx| state.open(kind, None, cx));
            }
            if check_updates {
                services::UpdateService::new(modal).check_on_startup(cx);
            }
        });
    })
    .detach();
}

#[cfg(test)]
mod keybinding_probe {
    use gpui_kit::component::input::ShowCompletions;
    use gpui_kit::{KeyBinding, KeyContext, Keystroke};

    #[test]
    fn test_ctrl_space_binding_matches_editor_context() {
        let binding = KeyBinding::new(
            "ctrl-space",
            ShowCompletions,
            Some("Input && mode == editor"),
        );

        // The keystroke itself must parse and match. Some(false) means the
        // single-keystroke binding is fully consumed by one typed keystroke.
        let typed = Keystroke::parse("ctrl-space").unwrap();
        assert_eq!(
            binding.match_keystrokes(&[typed]),
            Some(false),
            "ctrl-space keystroke must match the binding"
        );

        // The editor's key context must satisfy the predicate.
        let predicate = binding.predicate().expect("binding has a context");
        let editor_context = KeyContext::parse("Input mode=editor").unwrap();
        assert!(
            predicate.eval(&[editor_context]),
            "editor key context must satisfy the binding predicate"
        );

        // A non-editor context must NOT trigger the binding.
        let other = KeyContext::parse("Sidebar").unwrap();
        assert!(!predicate.eval(&[other]));
    }
}
