//! Windows registry read helpers for Smcfancontrol Portable Mac.

pub const APP_KEY: &str = "Software\\Smcfancontrol\\Smcfancontrol Portable Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Smcfancontrol Portable Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Smcfancontrol Portable Mac") },
        RegValue { name: "Version",     value: String::from("v2.1.18") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Smcfancontrol Portable Mac") },
        RegValue { name: "Publisher",       value: String::from("Smcfancontrol") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Smcfancontrol Portable Mac\\uninstall.exe\"") },
    ]
}
