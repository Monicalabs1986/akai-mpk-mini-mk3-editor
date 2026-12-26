//! Windows registry read helpers for Akai Mpk Mini Mk3 Editor.

pub const APP_KEY: &str = "Software\\Akai\\Akai Mpk Mini Mk3 Editor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Akai Mpk Mini Mk3 Editor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Akai Mpk Mini Mk3 Editor") },
        RegValue { name: "Version",     value: String::from("v4.8.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Akai Mpk Mini Mk3 Editor") },
        RegValue { name: "Publisher",       value: String::from("Akai") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Akai Mpk Mini Mk3 Editor\\uninstall.exe\"") },
    ]
}
