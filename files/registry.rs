//! Windows registry read helpers for Gforce Impoberheim Sem.

pub const APP_KEY: &str = "Software\\Gforce\\Gforce Impoberheim Sem";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gforce Impoberheim Sem";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gforce Impoberheim Sem") },
        RegValue { name: "Version",     value: String::from("v2.3.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gforce Impoberheim Sem") },
        RegValue { name: "Publisher",       value: String::from("Gforce") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gforce Impoberheim Sem\\uninstall.exe\"") },
    ]
}
