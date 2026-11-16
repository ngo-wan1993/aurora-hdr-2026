//! Windows registry read helpers for Aurora Hdr 2026.

pub const APP_KEY: &str = "Software\\Aurora\\Aurora Hdr 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Aurora Hdr 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Aurora Hdr 2026") },
        RegValue { name: "Version",     value: String::from("v1.8.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Aurora Hdr 2026") },
        RegValue { name: "Publisher",       value: String::from("Aurora") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Aurora Hdr 2026\\uninstall.exe\"") },
    ]
}
