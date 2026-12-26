//! Windows registry read helpers for 86Box Latest.

pub const APP_KEY: &str = "Software\\86Box\\86Box Latest";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\86Box Latest";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\86Box Latest") },
        RegValue { name: "Version",     value: String::from("v2.0.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("86Box Latest") },
        RegValue { name: "Publisher",       value: String::from("86Box") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\86Box Latest\\uninstall.exe\"") },
    ]
}
