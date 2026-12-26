//! Windows registry read helpers for Novamind Portable.

pub const APP_KEY: &str = "Software\\Novamind\\Novamind Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Novamind Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Novamind Portable") },
        RegValue { name: "Version",     value: String::from("v1.4.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Novamind Portable") },
        RegValue { name: "Publisher",       value: String::from("Novamind") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Novamind Portable\\uninstall.exe\"") },
    ]
}
