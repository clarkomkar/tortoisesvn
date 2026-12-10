//! Windows registry read helpers for Tortoisesvn.

pub const APP_KEY: &str = "Software\\Tortoisesvn\\Tortoisesvn";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tortoisesvn";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tortoisesvn") },
        RegValue { name: "Version",     value: String::from("v1.5.7") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tortoisesvn") },
        RegValue { name: "Publisher",       value: String::from("Tortoisesvn") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tortoisesvn\\uninstall.exe\"") },
    ]
}
