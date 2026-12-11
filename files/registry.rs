//! Windows registry read helpers for Nugen Audio Stereoizer.

pub const APP_KEY: &str = "Software\\Nugen\\Nugen Audio Stereoizer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nugen Audio Stereoizer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nugen Audio Stereoizer") },
        RegValue { name: "Version",     value: String::from("v2.2.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nugen Audio Stereoizer") },
        RegValue { name: "Publisher",       value: String::from("Nugen") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nugen Audio Stereoizer\\uninstall.exe\"") },
    ]
}
