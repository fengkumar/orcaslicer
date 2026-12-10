//! Windows registry read helpers for Orcaslicer.

pub const APP_KEY: &str = "Software\\Orcaslicer\\Orcaslicer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Orcaslicer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Orcaslicer") },
        RegValue { name: "Version",     value: String::from("v2.0.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Orcaslicer") },
        RegValue { name: "Publisher",       value: String::from("Orcaslicer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Orcaslicer\\uninstall.exe\"") },
    ]
}
