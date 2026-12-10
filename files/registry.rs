//! Windows registry read helpers for Thermo Scientific Amira.

pub const APP_KEY: &str = "Software\\Thermo\\Thermo Scientific Amira";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Thermo Scientific Amira";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Thermo Scientific Amira") },
        RegValue { name: "Version",     value: String::from("v1.0.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Thermo Scientific Amira") },
        RegValue { name: "Publisher",       value: String::from("Thermo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Thermo Scientific Amira\\uninstall.exe\"") },
    ]
}
