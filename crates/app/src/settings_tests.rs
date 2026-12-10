use super::*;

#[test]
fn git_executable_is_optional_and_persisted() {
    let mut settings: AppSettings = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
    assert_eq!(settings.git_executable, None);
    assert_eq!(settings.git_environment, GitEnvironment::SystemAndHomebrew);

    let directory = tempfile::tempdir().unwrap();
    let config = directory.path().join("settings.json");
    let executable = directory.path().join("Git with spaces");
    settings.git_executable = Some(executable.clone());
    settings.git_environment = GitEnvironment::Zsh;
    settings.save_at(&config).unwrap();
    let preferences = AppPreferences::from_settings(&AppSettings::load_at(&config));
    assert_eq!(preferences.git_executable, Some(executable));
    assert_eq!(preferences.git_environment, GitEnvironment::Zsh);

    settings.git_executable = None;
    settings.save_at(&config).unwrap();
    assert_eq!(AppSettings::load_at(&config).git_executable, None);
}

#[test]
fn recent_request_limit_defaults_for_old_settings_and_round_trips() {
    let mut settings: AppSettings = serde_json::from_str(r#"{"theme":"dark"}"#).unwrap();
    assert_eq!(
        AppPreferences::from_settings(&settings).recent_request_limit,
        10
    );

    settings.recent_request_limit = 25;
    let restored: AppSettings =
        serde_json::from_str(&serde_json::to_string(&settings).unwrap()).unwrap();
    assert_eq!(restored.recent_request_limit, 25);
}

#[test]
fn test_theme_preference_loads_from_persisted_settings() {
    let temp_cfg =
        std::env::temp_dir().join(format!("zest_test_cfg_{}.json", uuid::Uuid::new_v4()));
    crate::settings::set_test_config_path(Some(temp_cfg.clone()));

    let mut settings = crate::settings::AppSettings::load();
    settings.theme = Some("dark".to_string());
    let _ = settings.save();
    let preferences = AppPreferences::from_settings(&AppSettings::load());
    assert_eq!(preferences.theme, crate::theme::ThemePreference::Dark);

    settings.theme = Some("light".to_string());
    let _ = settings.save();
    let preferences = AppPreferences::from_settings(&AppSettings::load());
    assert_eq!(preferences.theme, crate::theme::ThemePreference::Light);

    crate::settings::set_test_config_path(None);
    let _ = std::fs::remove_file(temp_cfg);
}
