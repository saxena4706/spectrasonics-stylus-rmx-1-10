//! Windows registry read helpers for Spectrasonics Stylus Rmx 1 10.

pub const APP_KEY: &str = "Software\\Spectrasonics\\Spectrasonics Stylus Rmx 1 10";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spectrasonics Stylus Rmx 1 10";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spectrasonics Stylus Rmx 1 10") },
        RegValue { name: "Version",     value: String::from("v4.7.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spectrasonics Stylus Rmx 1 10") },
        RegValue { name: "Publisher",       value: String::from("Spectrasonics") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spectrasonics Stylus Rmx 1 10\\uninstall.exe\"") },
    ]
}
