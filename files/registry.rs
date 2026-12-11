//! Windows registry read helpers for Navicat For Postgresql 17.

pub const APP_KEY: &str = "Software\\Navicat\\Navicat For Postgresql 17";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Navicat For Postgresql 17";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Navicat For Postgresql 17") },
        RegValue { name: "Version",     value: String::from("v2.8.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Navicat For Postgresql 17") },
        RegValue { name: "Publisher",       value: String::from("Navicat") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Navicat For Postgresql 17\\uninstall.exe\"") },
    ]
}
