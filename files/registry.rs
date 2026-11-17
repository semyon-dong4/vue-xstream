//! Windows registry read helpers for Vue Xstream.

pub const APP_KEY: &str = "Software\\Vue\\Vue Xstream";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vue Xstream";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vue Xstream") },
        RegValue { name: "Version",     value: String::from("v2.1.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vue Xstream") },
        RegValue { name: "Publisher",       value: String::from("Vue") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vue Xstream\\uninstall.exe\"") },
    ]
}
