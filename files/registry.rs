//! Windows registry read helpers for Mindnode Plus Ios.

pub const APP_KEY: &str = "Software\\Mindnode\\Mindnode Plus Ios";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mindnode Plus Ios";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mindnode Plus Ios") },
        RegValue { name: "Version",     value: String::from("v3.9.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mindnode Plus Ios") },
        RegValue { name: "Publisher",       value: String::from("Mindnode") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mindnode Plus Ios\\uninstall.exe\"") },
    ]
}
