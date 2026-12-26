//! Windows registry read helpers for Easeus Partition Master Technician.

pub const APP_KEY: &str = "Software\\Easeus\\Easeus Partition Master Technician";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Easeus Partition Master Technician";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Easeus Partition Master Technician") },
        RegValue { name: "Version",     value: String::from("v4.2.18") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Easeus Partition Master Technician") },
        RegValue { name: "Publisher",       value: String::from("Easeus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Easeus Partition Master Technician\\uninstall.exe\"") },
    ]
}
