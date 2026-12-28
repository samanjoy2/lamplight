<p align="center">
  <img src="icon.svg" width="112" alt="Lamplight logo, a warm light bulb" />
</p>

<h1 align="center">Lamplight</h1>

<p align="center">
  Your lights and screens, one click away on Windows and Mac.<br />
  Dim a lamp, darken your monitors, or switch the whole desk to Night.
</p>

<p align="center">
  <a href="https://github.com/samanjoy2/lamplight/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/samanjoy2/lamplight?style=flat-square&amp;color=ffc873&amp;label=release" /></a>
  <a href="https://github.com/samanjoy2/lamplight/releases/latest"><img alt="Download for Windows" src="https://img.shields.io/badge/download-Windows-ffc873?style=flat-square" /></a>
  <a href="https://github.com/samanjoy2/lamplight/releases/latest"><img alt="Download for macOS" src="https://img.shields.io/badge/download-macOS-ffc873?style=flat-square&amp;logo=apple" /></a>
  <a href="https://github.com/samanjoy2/lamplight/actions/workflows/build.yml"><img alt="Build status" src="https://img.shields.io/github/actions/workflow/status/samanjoy2/lamplight/build.yml?branch=main&amp;style=flat-square" /></a>
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-273e43?style=flat-square" /></a>
</p>

<p align="center">
  <a href="#download"><strong>Download</strong></a>
  · <a href="#what-you-can-do">Features</a>
  · <a href="#screenshots">Screenshots</a>
  · <a href="#getting-started">Getting started</a>
  · <a href="#modes">Modes</a>
  · <a href="#screens">Screens</a>
  · <a href="#devices">Devices</a>
  · <a href="#privacy">Privacy</a>
  · <a href="#build-from-source">Build from source</a>
</p>

![Lamplight's panel with modes, lights, a plug and screens, in front of the editor for the Night mode](docs/screenshots/hero.webp)

## Download

Get the newest version from the [latest release](https://github.com/samanjoy2/lamplight/releases/latest). Under **Assets**, choose the file for your computer:

| Your computer | File |
| --- | --- |
| Windows 10 or 11 (64-bit) | `Lamplight_<version>_x64-setup.exe` |
| Mac with macOS 12 or later, Apple or Intel chip | `Lamplight_<version>_universal.dmg` |

- **Windows:** run the installer. It is not signed yet, so Windows may warn you. Choose **More info → Run anyway**.
- **Mac:** open the DMG and drag Lamplight into Applications. The app is not notarized by Apple, so macOS may block the first launch. Allow it in **System Settings → Privacy & Security**.

**Updating:** quit Lamplight and install the new version over the old one. Your devices and login stay.

## What you can do

| | |
| --- | --- |
| **Set the light in one click** | 1%, 25%, 50%, 75% and 100% are always there. Drag the bar for anything in between. |
| **Dim your monitors too** | Laptop screens and most desktop monitors change their real brightness. Others get a dark layer instead. |
| **Switch everything with modes** | Day, Work, Movie and Night set your lights, screens, wallpaper and theme together. Change them or make your own. |
| **Stay in your work** | A small panel opens from the taskbar or menu bar, and closes when you click anywhere else. |
| **See every device** | Each bulb, light strip and plug has its own card, with its name, state and switch. |
| **Add devices easily** | Lamplight finds Tapo devices on your Wi-Fi and lists them by type. One login covers them all. |
| **Change all lights at once** | Right-click the icon to set every light together or turn them all off. Plugs are left alone. |
| **Use the keyboard** | With the panel open, pick a level, switch the device or close the panel without the mouse. |
| **Start with your computer** | Turn it on once and Lamplight is waiting whenever you sign in. |
| **Enjoy looking at it** | Clear glass that lets your wallpaper through, slim sliders and smooth motion. It respects your system's reduced motion setting. |

## Screenshots

<table>
  <tr>
    <td align="center" width="50%"><strong>One light</strong></td>
    <td align="center" width="50%"><strong>The whole home</strong></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/panel-one.png" width="340" alt="Panel with the Night mode chosen, one light at 50 percent and two screens" /></td>
    <td align="center" valign="top"><img src="docs/screenshots/panel-four.png" width="340" alt="Panel with modes, three lights, a plug and two screens" /></td>
  </tr>
  <tr>
    <td align="center" width="50%"><strong>Modes</strong></td>
    <td align="center" width="50%"><strong>Make a mode your own</strong></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/modes.png" width="340" alt="List of the modes Day, Work, Movie and Night with what each one does" /></td>
    <td align="center" valign="top"><img src="docs/screenshots/mode-editor.png" width="340" alt="Editor for the Night mode with lights, screens, wallpaper and theme" /></td>
  </tr>
  <tr>
    <td align="center" width="50%"><strong>Add a device</strong></td>
    <td align="center" width="50%"><strong>Devices and screens</strong></td>
  </tr>
  <tr>
    <td align="center" valign="top"><img src="docs/screenshots/add-device.png" width="340" alt="Add a device page with the login fields and three devices found on the Wi-Fi" /></td>
    <td align="center" valign="top"><img src="docs/screenshots/settings.png" width="340" alt="Settings with the list of devices and the screens" /></td>
  </tr>
</table>

The screenshots show the 1.3.0 interface with invented devices, over a sample background. How much of your desktop shows through depends on your system.

## Getting started

1. Set up your device in the Tapo app first, and connect your computer to the same network.
2. Open Lamplight. Enter your Tapo app email and password, then choose **Add** next to each device.
3. Click the Lamplight icon by the clock on Windows, or in the menu bar on a Mac.

On a Mac, choose **Allow** when it asks to find devices on local networks, then **Search again**. It also asks once before a mode may change the wallpaper. If you can't see the icon on Windows, click the small arrow by the clock and drag Lamplight onto the taskbar.

### Keyboard

These work while the panel is open, for the light or screen you used last:

| Key | What it does |
| --- | --- |
| `1` `2` `3` `4` `5` | 1%, 25%, 50%, 75%, 100% |
| `0` | Switch the device on or off |
| `Esc` | Close the panel |

## Modes

Click a mode at the top of the panel, or right-click the icon by the clock. To change one, open **Settings → Modes**.

| Mode | Lights | Screens | Wallpaper | Theme |
| --- | --- | --- | --- | --- |
| **Day** | 100% | 80% | Your own | Your own |
| **Work** | 75% | 60% | Your own | Your own |
| **Movie** | 1% | 50% | Black | Dark |
| **Night** | 1% | 20% | Midnight | Dark |

- **Keep** leaves that part as it is.
- **My own** goes back to what you had before a mode changed it. On Windows that includes a slideshow. Windows Spotlight comes back as a normal picture.
- Plugs are never part of a mode.

## Screens

| Screen | How it is dimmed |
| --- | --- |
| **Laptop, iMac or Apple display** | Real brightness, through the system |
| **Desktop monitor on Windows** | Real brightness over the display cable, if the monitor supports DDC/CI |
| **Any other monitor** | The picture is darkened. The backlight stays the same |

If a monitor only gets darkened on Windows, look for **DDC/CI** in the monitor's own menu and turn it on. Some adapters and docks block it. **Settings → Devices** shows which way each screen uses.

## Devices

| Type | Switch | Brightness |
| --- | --- | --- |
| **Bulbs**, such as the L510 | Yes | Yes |
| **Light strips**, such as the L930 | Yes | Yes |
| **Smart plugs**, such as the P110 | Yes | |

Lamplight is developed with a real L510. Light strips and plugs have been tested with simulated devices only, so please [report](https://github.com/samanjoy2/lamplight/issues) how yours works. Colours, power strips, cameras and hubs are not supported yet.

<details>
<summary><strong>A device is not found or does not answer</strong></summary>

- Check that it has power and that it works in the Tapo app.
- Check that your computer is on the same network, not on a guest Wi-Fi or a VPN.
- Choose **Search again**, or type the device's address. The Tapo app shows it in the device's settings.

</details>

<details>
<summary><strong>The login is not accepted</strong></summary>

Use the same email and password as in the Tapo app. The password is case-sensitive. Tapo devices lock themselves for a while after several wrong passwords, so Lamplight never repeats one that was turned down.

</details>

## Privacy

| Data | Where it goes |
| --- | --- |
| **Your Tapo login** | Windows Credential Manager or the macOS Keychain. It is used to sign in to your devices. |
| **Commands** | Straight from your computer to the device, over your own network. |
| **Devices and modes** | Files on your computer. |
| **Usage data** | None is collected. Lamplight has no account, server or ads of its own. |

**Settings → Sign out** deletes the saved login and the list of devices.

## Build from source

You need [Node.js 22+](https://nodejs.org), [Rust](https://rustup.rs) and [Tauri's prerequisites](https://tauri.app/start/prerequisites/) for your system.

```sh
git clone https://github.com/samanjoy2/lamplight.git
cd lamplight
npm install
npm run desktop
```

`npm run desktop` runs the app with live reload. `npm run installer` builds the installer for the system you are on, under `src-tauri/target/release/bundle`.

GitHub builds both versions on every change to the code, then installs and starts each one. Pushing a tag such as `v1.2.0` also publishes a release.

### Project layout

```text
src/                        React interface: panel, modes and settings
src-tauri/src/main.rs       Tray icon and commands
src-tauri/src/windows.rs    Panel and settings windows
src-tauri/src/home.rs       List of devices
src-tauri/src/device.rs     Login and commands for one device
src-tauri/src/discovery.rs  Finding devices on the network
src-tauri/src/modes.rs      Modes, with desktop_*.rs for the wallpaper and theme
src-tauri/src/screens.rs    Screen brightness, with display_*.rs for each system
src-tauri/src/store.rs      Saved login and devices
docs/screenshots/           Pictures on this page
```

## Help

- [All releases and what changed](https://github.com/samanjoy2/lamplight/releases)
- [Report a problem or suggest something](https://github.com/samanjoy2/lamplight/issues)

When reporting a problem, include your Lamplight version, your device's model and the message you see. Never include your Tapo password.

## Credits and license

Lamplight is released under the [MIT license](LICENSE). It is built with [Tauri](https://tauri.app), [React](https://react.dev), [Motion](https://motion.dev) and the [`tapo`](https://github.com/mihai-dinculescu/tapo) crate by Mihai Dinculescu.

Lamplight is an independent project. It is not made by or connected to TP-Link. Tapo is a trademark of TP-Link.
