//! Windows registry read helpers for Ik Multimedia Hammond B 3X.

pub const APP_KEY: &str = "Software\\Ik\\Ik Multimedia Hammond B 3X";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ik Multimedia Hammond B 3X";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ik Multimedia Hammond B 3X") },
        RegValue { name: "Version",     value: String::from("v4.6.6") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ik Multimedia Hammond B 3X") },
        RegValue { name: "Publisher",       value: String::from("Ik") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ik Multimedia Hammond B 3X\\uninstall.exe\"") },
    ]
}
