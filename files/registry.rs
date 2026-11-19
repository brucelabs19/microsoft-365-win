//! Windows registry read helpers for Microsoft 365.

pub const APP_KEY: &str = "Software\\Microsoft\\Microsoft 365";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Microsoft 365";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Microsoft 365") },
        RegValue { name: "Version",     value: String::from("v3.6.13") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Microsoft 365") },
        RegValue { name: "Publisher",       value: String::from("Microsoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Microsoft 365\\uninstall.exe\"") },
    ]
}
