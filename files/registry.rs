//! Windows registry read helpers for Veed Ai Pro.

pub const APP_KEY: &str = "Software\\Veed\\Veed Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Veed Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Veed Ai Pro") },
        RegValue { name: "Version",     value: String::from("v4.1.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Veed Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Veed") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Veed Ai Pro\\uninstall.exe\"") },
    ]
}
