//! Logs in to one device and sends it commands.

use std::time::Duration;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use tapo::{ApiClient, Error, LightHandler};

use crate::discovery::search;

const TIMEOUT: Duration = Duration::from_secs(10);

/// What a device is, for its icon and its controls.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Bulb,
    Strip,
    Plug,
}

impl Kind {
    /// `None` for a device that this app cannot control, such as a camera, a
    /// hub, or a power strip, whose sockets are switched one by one.
    pub fn of(device_type: &str, model: &str) -> Option<Self> {
        match device_type {
            "SMART.TAPOBULB" if model.starts_with("L9") => Some(Self::Strip),
            "SMART.TAPOBULB" => Some(Self::Bulb),
            "SMART.TAPOPLUG" if !model.starts_with("P3") => Some(Self::Plug),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Problem {
    /// The device turned the password down.
    Credentials,
    /// The device locked itself after too many wrong passwords.
    Locked,
    /// The device refuses local control, or speaks a protocol we cannot.
    Unsupported,
    /// The device answered with something the app cannot read.
    Unexpected,
    /// No answer, or a session that has ended. Worth trying again.
    Network,
    /// Not a type of device that this app can control.
    Unknown,
}

#[derive(Clone, Debug, Serialize)]
pub struct Failure {
    pub kind: Problem,
    pub message: String,
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        let message = error.to_string();
        // The crate does not export `TapoResponseError`, so the kind is read
        // from its text. A wrong password must never be retried
        // automatically: the bulb locks itself after a few.
        let kind = if message.contains("TPAP_AUTH_ATTEMPTS_LIMIT") {
            Problem::Locked
        } else if message.contains("TPAP_CREDENTIALS") || message.contains("HASH_MISMATCH") {
            Problem::Credentials
        } else if message.contains("FORBIDDEN")
            || matches!(error, Error::UnsupportedProtocol { .. })
        {
            Problem::Unsupported
        } else if matches!(error, Error::Serde(_)) {
            Problem::Unexpected
        } else {
            Problem::Network
        };
        Self { kind, message }
    }
}

#[derive(Clone, Debug)]
pub struct State {
    pub on: bool,
    /// `None` for a device that only switches on and off.
    pub brightness: Option<u8>,
    pub name: String,
    pub model: String,
    pub mac: String,
    pub kind: Kind,
}

/// What is needed to log in to a device.
#[derive(Clone)]
pub struct Profile {
    pub ip: String,
    /// Finds the device again when the router gives it a new address.
    pub mac: Option<String>,
    pub email: String,
    pub password: String,
}

#[derive(Clone, Copy)]
pub enum Action {
    Read,
    Brightness(u8),
    Power(bool),
}

pub struct Session {
    profile: Profile,
    link: Option<(LightHandler, State)>,
    /// Why the device must not be asked again until the user signs in anew.
    blocked: Option<Failure>,
}

impl Session {
    pub fn new(profile: Profile) -> Self {
        Self {
            profile,
            link: None,
            blocked: None,
        }
    }

    pub fn block(&mut self, failure: Failure) {
        self.link = None;
        self.blocked = Some(failure);
    }

    pub fn ip(&self) -> &str {
        &self.profile.ip
    }

    /// Runs `action`, logging in first when there is no working connection.
    pub async fn run(&mut self, action: Action) -> Result<State, Failure> {
        if let Some(failure) = &self.blocked {
            return Err(failure.clone());
        }
        if self.link.is_some() {
            match self.apply(action).await {
                Err(failure) if failure.kind == Problem::Network => self.link = None,
                result => return result,
            }
        }
        if let Err(failure) = self.reconnect().await {
            // Only these can go away by themselves.
            if !matches!(failure.kind, Problem::Network | Problem::Unexpected) {
                self.block(failure.clone());
            }
            return Err(failure);
        }
        match action {
            // Logging in has just read the state.
            Action::Read => Ok(self.link.as_ref().expect("just connected").1.clone()),
            action => self.apply(action).await,
        }
    }

    async fn reconnect(&mut self) -> Result<(), Failure> {
        let result = self.login().await;
        let lost = matches!(&result, Err(failure) if failure.kind == Problem::Network);
        if !lost || self.profile.mac.is_none() {
            return result;
        }

        let mut ip = None;
        search(|found| {
            if Some(&found.mac) == self.profile.mac.as_ref() {
                ip = Some(found.ip);
            }
            ip.is_none()
        })
        .await;
        match ip {
            Some(ip) if ip != self.profile.ip => {
                self.profile.ip = ip;
                self.login().await
            }
            _ => result,
        }
    }

    async fn login(&mut self) -> Result<(), Failure> {
        // Every device this app controls takes the same few commands, so one
        // handler does for all of them.
        let light = ApiClient::new(&self.profile.email, &self.profile.password)
            .with_timeout(TIMEOUT)
            .l510(&self.profile.ip)
            .await?;
        let state = read(&light).await?;
        self.profile.mac = Some(state.mac.clone());
        self.link = Some((light, state));
        Ok(())
    }

    async fn apply(&mut self, action: Action) -> Result<State, Failure> {
        let Some((light, state)) = &mut self.link else {
            return Err(Failure {
                kind: Problem::Network,
                message: "Not connected".into(),
            });
        };
        let sent = match action {
            Action::Read => {
                *state = read(light).await?;
                return Ok(state.clone());
            }
            Action::Brightness(value) => light.set_brightness(value.clamp(1, 100)).await,
            Action::Power(true) => light.on().await,
            Action::Power(false) => light.off().await,
        };
        match sent {
            Ok(()) => match action {
                Action::Brightness(value) => {
                    state.brightness = Some(value.clamp(1, 100));
                    state.on = true;
                }
                Action::Power(on) => state.on = on,
                Action::Read => {}
            },
            // The device answered in a shape the crate does not know, so ask it
            // what it is doing now instead of calling it offline.
            Err(Error::Serde(_)) => *state = read(light).await?,
            Err(error) => return Err(error.into()),
        }
        Ok(state.clone())
    }
}

/// Reads only the fields the app shows. The crate's typed reply also requires
/// some twenty others, which differ between firmware versions.
async fn read(light: &LightHandler) -> Result<State, Failure> {
    let info = light.get_device_info_json().await?;
    let text = |key: &str| info[key].as_str().unwrap_or_default();
    let model = text("model").to_string();
    let Some(kind) = Kind::of(text("type"), &model) else {
        return Err(Failure {
            kind: Problem::Unknown,
            message: format!("{} {model}", text("type")),
        });
    };
    let Some(on) = info["device_on"].as_bool() else {
        return Err(Failure {
            kind: Problem::Unexpected,
            message: "The status has no `device_on`".into(),
        });
    };
    let name = STANDARD
        .decode(text("nickname"))
        .ok()
        .and_then(|name| String::from_utf8(name).ok())
        .unwrap_or_default();
    Ok(State {
        on,
        brightness: info["brightness"]
            .as_u64()
            .and_then(|value| u8::try_from(value).ok()),
        name,
        mac: text("mac").to_string(),
        model,
        kind,
    })
}
