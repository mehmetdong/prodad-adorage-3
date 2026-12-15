//! Windows registry read helpers for Prodad Adorage 3.

pub const APP_KEY: &str = "Software\\Prodad\\Prodad Adorage 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Prodad Adorage 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Prodad Adorage 3") },
        RegValue { name: "Version",     value: String::from("v1.5.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Prodad Adorage 3") },
        RegValue { name: "Publisher",       value: String::from("Prodad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Prodad Adorage 3\\uninstall.exe\"") },
    ]
}
