//! Windows registry read helpers for Garritan Aria Player.

pub const APP_KEY: &str = "Software\\Garritan\\Garritan Aria Player";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Garritan Aria Player";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Garritan Aria Player") },
        RegValue { name: "Version",     value: String::from("v2.3.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Garritan Aria Player") },
        RegValue { name: "Publisher",       value: String::from("Garritan") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Garritan Aria Player\\uninstall.exe\"") },
    ]
}
