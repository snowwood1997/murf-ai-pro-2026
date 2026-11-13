//! Windows registry read helpers for Murf Ai Pro 2026.

pub const APP_KEY: &str = "Software\\Murf\\Murf Ai Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Murf Ai Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Murf Ai Pro 2026") },
        RegValue { name: "Version",     value: String::from("v1.9.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Murf Ai Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Murf") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Murf Ai Pro 2026\\uninstall.exe\"") },
    ]
}
