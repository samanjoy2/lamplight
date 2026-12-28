//! What is kept between starts. The login lives in Windows Credential
//! Manager or the Mac's Keychain, never in a file; the list of devices is not a secret and is a file.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::device::Kind;

/// The Tapo account that the devices belong to.
#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Device {
    /// Never changes, unlike the address and the name.
    pub id: String,
    pub ip: String,
    pub mac: Option<String>,
    pub name: String,
    pub model: String,
    pub kind: Kind,
    /// The device turned the password down. It must not be tried again on
    /// every start, because the device would lock itself.
    #[serde(default)]
    pub rejected: bool,
}

pub struct Store {
    pub service: &'static str,
    pub file: PathBuf,
}

impl Store {
    fn vault(&self) -> keyring::Result<keyring::Entry> {
        keyring::Entry::new(self.service, "bulb")
    }

    pub fn load(&self) -> (Option<Account>, Vec<Device>) {
        let saved: Value = self
            .vault()
            .and_then(|vault| vault.get_password())
            .ok()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        let account: Option<Account> = serde_json::from_value(saved.clone()).ok();

        let devices = match fs::read_to_string(&self.file) {
            Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
            // Up to version 1.0 there was one bulb, saved with the login.
            Err(_) => match saved["ip"].as_str() {
                Some(ip) => {
                    let device = Device {
                        id: saved["id"].as_str().unwrap_or(ip).to_string(),
                        ip: ip.to_string(),
                        mac: None,
                        name: String::new(),
                        model: "bulb".into(),
                        kind: Kind::Bulb,
                        rejected: false,
                    };
                    self.save_devices(std::slice::from_ref(&device));
                    vec![device]
                }
                None => Vec::new(),
            },
        };
        (account, devices)
    }

    pub fn save_account(&self, account: Option<&Account>) {
        let Ok(vault) = self.vault() else { return };
        let _ = match account.map(serde_json::to_string) {
            Some(Ok(json)) => vault.set_password(&json),
            _ => vault.delete_credential(),
        };
    }

    pub fn save_devices(&self, devices: &[Device]) {
        if let Some(folder) = self.file.parent() {
            let _ = fs::create_dir_all(folder);
        }
        if let Ok(json) = serde_json::to_string_pretty(devices) {
            let _ = fs::write(&self.file, json);
        }
    }
}
