//! Windows registry read helpers for Collabora Office 24.

pub const APP_KEY: &str = "Software\\Collabora\\Collabora Office 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Collabora Office 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Collabora Office 24") },
        RegValue { name: "Version",     value: String::from("v4.8.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Collabora Office 24") },
        RegValue { name: "Publisher",       value: String::from("Collabora") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Collabora Office 24\\uninstall.exe\"") },
    ]
}
