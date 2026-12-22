//! Windows registry read helpers for Tokyo Dawn Labs Tdr Vos Slickeq.

pub const APP_KEY: &str = "Software\\Tokyo\\Tokyo Dawn Labs Tdr Vos Slickeq";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tokyo Dawn Labs Tdr Vos Slickeq";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tokyo Dawn Labs Tdr Vos Slickeq") },
        RegValue { name: "Version",     value: String::from("v4.7.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tokyo Dawn Labs Tdr Vos Slickeq") },
        RegValue { name: "Publisher",       value: String::from("Tokyo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tokyo Dawn Labs Tdr Vos Slickeq\\uninstall.exe\"") },
    ]
}
