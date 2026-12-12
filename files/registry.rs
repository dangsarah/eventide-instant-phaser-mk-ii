//! Windows registry read helpers for Eventide Instant Phaser Mk Ii.

pub const APP_KEY: &str = "Software\\Eventide\\Eventide Instant Phaser Mk Ii";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Eventide Instant Phaser Mk Ii";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Eventide Instant Phaser Mk Ii") },
        RegValue { name: "Version",     value: String::from("v1.9.29") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Eventide Instant Phaser Mk Ii") },
        RegValue { name: "Publisher",       value: String::from("Eventide") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Eventide Instant Phaser Mk Ii\\uninstall.exe\"") },
    ]
}
