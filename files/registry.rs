//! Windows registry read helpers for Canon Digital Photo Pro 4.

pub const APP_KEY: &str = "Software\\Canon\\Canon Digital Photo Pro 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Canon Digital Photo Pro 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Canon Digital Photo Pro 4") },
        RegValue { name: "Version",     value: String::from("v4.8.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Canon Digital Photo Pro 4") },
        RegValue { name: "Publisher",       value: String::from("Canon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Canon Digital Photo Pro 4\\uninstall.exe\"") },
    ]
}
