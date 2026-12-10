//! Windows registry read helpers for Datamine Studio.

pub const APP_KEY: &str = "Software\\Datamine\\Datamine Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Datamine Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Datamine Studio") },
        RegValue { name: "Version",     value: String::from("v1.9.29") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Datamine Studio") },
        RegValue { name: "Publisher",       value: String::from("Datamine") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Datamine Studio\\uninstall.exe\"") },
    ]
}
