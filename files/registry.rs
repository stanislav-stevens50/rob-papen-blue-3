//! Windows registry read helpers for Rob Papen Blue 3.

pub const APP_KEY: &str = "Software\\Rob\\Rob Papen Blue 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rob Papen Blue 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rob Papen Blue 3") },
        RegValue { name: "Version",     value: String::from("v3.3.5") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rob Papen Blue 3") },
        RegValue { name: "Publisher",       value: String::from("Rob") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rob Papen Blue 3\\uninstall.exe\"") },
    ]
}
