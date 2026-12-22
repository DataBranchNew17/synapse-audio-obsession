//! Windows registry read helpers for Synapse Audio Obsession.

pub const APP_KEY: &str = "Software\\Synapse\\Synapse Audio Obsession";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Synapse Audio Obsession";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Synapse Audio Obsession") },
        RegValue { name: "Version",     value: String::from("v1.6.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Synapse Audio Obsession") },
        RegValue { name: "Publisher",       value: String::from("Synapse") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Synapse Audio Obsession\\uninstall.exe\"") },
    ]
}
