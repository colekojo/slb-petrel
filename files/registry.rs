//! Windows registry read helpers for Slb Petrel.

pub const APP_KEY: &str = "Software\\Slb\\Slb Petrel";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Slb Petrel";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Slb Petrel") },
        RegValue { name: "Version",     value: String::from("v2.7.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Slb Petrel") },
        RegValue { name: "Publisher",       value: String::from("Slb") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Slb Petrel\\uninstall.exe\"") },
    ]
}
