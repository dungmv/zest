#[cfg(any(target_os = "macos", test))]
pub(crate) mod command_line;
pub mod menu;
pub mod window;

pub use menu::init_app_menu;
pub use window::default_window_options;
