//! Windows registry read helpers for Serif Movieplus X6.

pub const APP_KEY: &str = "Software\\Serif\\Serif Movieplus X6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Serif Movieplus X6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Serif Movieplus X6") },
        RegValue { name: "Version",     value: String::from("v3.0.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Serif Movieplus X6") },
        RegValue { name: "Publisher",       value: String::from("Serif") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Serif Movieplus X6\\uninstall.exe\"") },
    ]
}
