//! All the devices, and the account they share.

use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::device::{Action, Failure, Kind, Problem, Profile, Session, State};
use crate::store::{Account, Device, Store};

/// A device as the windows show it.
#[derive(Clone, Debug, Serialize)]
pub struct View {
    #[serde(flatten)]
    pub device: Device,
    /// `None` until the device has answered for the first time.
    pub on: Option<bool>,
    pub brightness: Option<u8>,
    pub failure: Option<Failure>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Snapshot {
    pub email: Option<String>,
    pub devices: Vec<View>,
}

struct Entry {
    view: Mutex<View>,
    /// One per device, so that one that is offline never holds up the others.
    session: tokio::sync::Mutex<Session>,
}

pub struct Home {
    store: Store,
    account: Mutex<Option<Account>>,
    entries: Mutex<Vec<Arc<Entry>>>,
    on_change: Box<dyn Fn(Snapshot) + Send + Sync>,
}

impl Entry {
    fn new(device: Device, account: &Account) -> Self {
        let mut session = Session::new(Profile {
            ip: device.ip.clone(),
            mac: device.mac.clone(),
            email: account.email.clone(),
            password: account.password.clone(),
        });
        let failure = device.rejected.then(|| Failure {
            kind: Problem::Credentials,
            message: "The saved password was turned down before".into(),
        });
        if let Some(failure) = &failure {
            session.block(failure.clone());
        }
        Self {
            view: Mutex::new(View {
                device,
                on: None,
                brightness: None,
                failure,
            }),
            session: tokio::sync::Mutex::new(session),
        }
    }

    fn view(&self) -> View {
        self.view.lock().unwrap().clone()
    }

    /// Takes over what the device said. Returns whether that has to be saved.
    fn update(&self, ip: &str, result: Result<State, Failure>) -> bool {
        let mut view = self.view.lock().unwrap();
        let before = view.device.clone();
        match result {
            Ok(state) => {
                view.on = Some(state.on);
                view.brightness = state.brightness;
                view.failure = None;
                view.device.name = state.name;
                view.device.model = state.model;
                view.device.kind = state.kind;
                view.device.mac = Some(state.mac);
                view.device.ip = ip.to_string();
                view.device.rejected = false;
            }
            Err(failure) => {
                view.device.rejected = failure.kind == Problem::Credentials;
                view.failure = Some(failure);
            }
        }
        let after = &view.device;
        before.name != after.name
            || before.model != after.model
            || before.kind != after.kind
            || before.mac != after.mac
            || before.ip != after.ip
            || before.rejected != after.rejected
    }
}

impl Home {
    pub fn new(store: Store, on_change: impl Fn(Snapshot) + Send + Sync + 'static) -> Self {
        let (account, devices) = store.load();
        let entries = match &account {
            Some(account) => devices
                .into_iter()
                .map(|device| Arc::new(Entry::new(device, account)))
                .collect(),
            None => Vec::new(),
        };
        Self {
            store,
            account: Mutex::new(account),
            entries: Mutex::new(entries),
            on_change: Box::new(on_change),
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            email: self.account().map(|account| account.email),
            devices: self.entries().iter().map(|entry| entry.view()).collect(),
        }
    }

    fn account(&self) -> Option<Account> {
        self.account.lock().unwrap().clone()
    }

    fn entries(&self) -> Vec<Arc<Entry>> {
        self.entries.lock().unwrap().clone()
    }

    fn save_devices(&self) {
        let devices: Vec<_> = self
            .entries()
            .iter()
            .map(|entry| entry.view().device)
            .collect();
        self.store.save_devices(&devices);
    }

    fn changed(&self) {
        (self.on_change)(self.snapshot());
    }

    async fn act(&self, entry: &Entry, action: Action) {
        let mut session = entry.session.lock().await;
        let result = session.run(action).await;
        if entry.update(session.ip(), result) {
            self.save_devices();
        }
        drop(session);
        self.changed();
    }

    /// Runs `action` on the device `id`.
    pub async fn run(&self, id: &str, action: Action) {
        let entry = self
            .entries()
            .into_iter()
            .find(|entry| entry.view().device.id == id);
        if let Some(entry) = entry {
            self.act(&entry, action).await;
        }
    }

    /// Runs `action` on every device that `wanted` picks, all at once.
    pub async fn run_all(self: &Arc<Self>, action: Action, wanted: impl Fn(&View) -> bool) {
        let tasks: Vec<_> = self
            .entries()
            .into_iter()
            .filter(|entry| wanted(&entry.view()))
            .map(|entry| {
                let home = self.clone();
                tokio::spawn(async move { home.act(&entry, action).await })
            })
            .collect();
        for task in tasks {
            let _ = task.await;
        }
    }

    /// Logs in to the device at `ip` and adds it. Without an `account`, the
    /// saved one is used.
    pub async fn add(&self, ip: String, account: Option<Account>) -> Result<(), Failure> {
        let account = account.or_else(|| self.account()).ok_or(Failure {
            kind: Problem::Credentials,
            message: "No login was given".into(),
        })?;
        let mut session = Session::new(Profile {
            ip: ip.clone(),
            mac: None,
            email: account.email.clone(),
            password: account.password.clone(),
        });
        let state = session.run(Action::Read).await?;

        let entry = Entry {
            view: Mutex::new(View {
                device: Device {
                    id: state.mac.clone(),
                    ip: ip.clone(),
                    mac: None,
                    name: String::new(),
                    model: String::new(),
                    kind: Kind::Bulb,
                    rejected: false,
                },
                on: None,
                brightness: None,
                failure: None,
            }),
            session: tokio::sync::Mutex::new(session),
        };
        let mac = state.mac.clone();
        entry.update(&ip, Ok(state));

        {
            let mut entries = self.entries.lock().unwrap();
            let entry = Arc::new(entry);
            // Adding a device again replaces it.
            match entries
                .iter()
                .position(|entry| entry.view().device.mac.as_ref() == Some(&mac))
            {
                Some(index) => entries[index] = entry,
                None => entries.push(entry),
            }
        }
        self.store.save_account(Some(&account));
        *self.account.lock().unwrap() = Some(account);
        self.save_devices();
        self.changed();
        Ok(())
    }

    /// Signs in anew, after the devices turned the saved password down. Stops
    /// at the first device that turns this one down too.
    pub async fn sign_in(&self, account: Account) -> Result<(), Failure> {
        let mut entries = Vec::new();
        for old in self.entries() {
            let device = Device {
                rejected: false,
                ..old.view().device
            };
            let entry = Entry::new(device, &account);
            let mut session = entry.session.lock().await;
            let result = session.run(Action::Read).await;
            if let Err(failure) = &result
                && matches!(failure.kind, Problem::Credentials | Problem::Locked)
            {
                return Err(failure.clone());
            }
            entry.update(session.ip(), result);
            drop(session);
            entries.push(Arc::new(entry));
        }
        *self.entries.lock().unwrap() = entries;
        self.store.save_account(Some(&account));
        *self.account.lock().unwrap() = Some(account);
        self.save_devices();
        self.changed();
        Ok(())
    }

    pub fn remove(&self, id: &str) {
        self.entries
            .lock()
            .unwrap()
            .retain(|entry| entry.view().device.id != id);
        self.save_devices();
        self.changed();
    }

    /// Forgets the login and every device.
    pub fn sign_out(&self) {
        self.entries.lock().unwrap().clear();
        *self.account.lock().unwrap() = None;
        self.store.save_account(None);
        self.save_devices();
        self.changed();
    }
}
