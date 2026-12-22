//! Windows registry read helpers for Patronus Ai.

pub const APP_KEY: &str = "Software\\Patronus\\Patronus Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Patronus Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Patronus Ai") },
        RegValue { name: "Version",     value: String::from("v4.2.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Patronus Ai") },
        RegValue { name: "Publisher",       value: String::from("Patronus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Patronus Ai\\uninstall.exe\"") },
    ]
}
