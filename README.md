# Lamplight

A small app for Windows and Mac that controls Tapo bulbs, light strips and plugs over your own Wi-Fi. Built with Tauri, Rust and React.

<p>
  <img src="docs/panel.png" width="320" alt="The panel, with a card for each device" />
  <img src="docs/settings.png" width="320" alt="The settings window, with the list of devices" />
</p>

## Install

Download the newest version from this repository's Releases page.

- **Windows 10 or 11:** run the `setup.exe`. If Windows warns you, choose "More info", then "Run anyway".
- **macOS 12 or later, Intel or Apple silicon:** open the `.dmg` and drag Lamplight to Applications. The first time, macOS blocks it: go to System Settings > Privacy & Security and choose "Open Anyway". Then allow it to find devices on your local network.

The warnings appear because the app is not signed with a paid developer certificate.

## Use

1. The settings open and find your devices. Sign in once with your Tapo app email and password, then click Add next to each device.
2. Click the Lamplight icon by the clock on Windows, or in the menu bar on a Mac. Each device has a switch, and lights also have a brightness bar and 1%, 25%, 50%, 75% and 100%.

In the panel, keys `1` to `5` pick the five levels for the open device, `0` switches it on or off, and `Esc` closes the panel. Right-click the icon to set all lights at once, open the settings, or quit. Plugs are left out of "All lights".

The login is kept in Windows Credential Manager or the Mac's Keychain. "Sign out" deletes it. Power strips, cameras and hubs are not supported.

## Develop

You need Node.js and Rust.

| Command | What it does |
| --- | --- |
| `npm install` | Installs the interface's packages |
| `npm run desktop` | Runs the app with live reload |
| `npm run installer` | Builds the installer for the system you are on |

- `src/`: the React interface
- `src-tauri/src/home.rs`: the list of devices
- `src-tauri/src/device.rs`: logs in to one device and sends commands, using the [`tapo`](https://crates.io/crates/tapo) crate
- `src-tauri/src/discovery.rs`: finds devices on the network
- `src-tauri/src/store.rs`: the saved login and devices
- `src-tauri/src/windows.rs`: the panel and the settings window
- `src-tauri/src/main.rs`: the tray icon and the commands

GitHub builds both versions on every push to `main`. Pushing a tag such as `v1.2.0` also publishes them as a release.

Devices lock themselves after several wrong passwords, so the app never retries a password that was turned down.

Lamplight is not made by or connected to TP-Link.
