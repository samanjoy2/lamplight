import { invoke } from "@tauri-apps/api/core";
import { words } from "./platform";

export type Kind = "bulb" | "strip" | "plug";
export type Failure = {
  kind: "credentials" | "locked" | "unsupported" | "unexpected" | "network" | "unknown";
  message: string;
};
export type Device = {
  id: string;
  ip: string;
  mac: string | null;
  name: string;
  model: string;
  kind: Kind;
  /** Null until the device has answered for the first time. */
  on: boolean | null;
  brightness: number | null;
  failure: Failure | null;
};
export type Home = { email: string | null; devices: Device[] };
export type Found = { ip: string; mac: string; model: string; kind: Kind };
export type Account = { email: string; password: string };

/** "builtIn" and "cable" change the real brightness, "overlay" only darkens the picture. */
export type Screen = { id: string; name: string; method: "builtIn" | "cable" | "overlay"; brightness: number };
export type Look = "keep" | "mine" | "light" | "dark";
export type Mode = {
  id: string;
  name: string;
  icon: string;
  /** 0 is off. Null leaves them as they are. */
  lights: number | null;
  screens: number | null;
  /** "keep", "mine", a built-in picture, or the path of one. */
  wallpaper: string;
  look: Look;
};
export type Modes = { modes: Mode[]; active: string | null };

export const snapshot = () => invoke<Home>("snapshot");
export const refresh = () => invoke<void>("refresh");
export const refreshDevice = (id: string) => invoke<void>("refresh_device", { id });
export const setBrightness = (id: string, value: number) => invoke<void>("set_brightness", { id, value });
export const setPower = (id: string, on: boolean) => invoke<void>("set_power", { id, on });
export const discover = () => invoke<void>("discover");
export const addDevice = (ip: string, account: Account | null) => invoke<void>("add_device", { ip, account });
export const signIn = (account: Account) => invoke<void>("sign_in", { account });
export const removeDevice = (id: string) => invoke<void>("remove_device", { id });
export const signOut = () => invoke<void>("sign_out");
export const screens = () => invoke<Screen[]>("screens");
export const refreshScreens = () => invoke<void>("refresh_screens");
export const setScreen = (id: string, value: number) => invoke<void>("set_screen", { id, value });
export const modes = () => invoke<Modes>("modes");
export const applyMode = (id: string) => invoke<void>("apply_mode", { id });
export const saveMode = (mode: Mode) => invoke<void>("save_mode", { mode });
export const removeMode = (id: string) => invoke<void>("remove_mode", { id });
export const choosePicture = () => invoke<string | null>("choose_picture");
export const openSettings = (add = false) => invoke<void>("open_settings", { add });
export const closePanel = () => invoke<void>("close_panel");
export const resizePanel = (height: number) => invoke<void>("resize_panel", { height });
export const startsWithWindows = () => invoke<boolean>("starts_with_windows");
export const startWithWindows = (enabled: boolean) => invoke<boolean>("start_with_windows", { enabled });

export const TYPES: Record<Kind, string> = { bulb: "Light bulb", strip: "Light strip", plug: "Smart plug" };

export const title = (device: Device) => device.name || `Tapo ${device.model}`;

/** A problem that asking again can fix, unlike a wrong password. */
export const canRetry = (failure: Failure) => failure.kind === "network" || failure.kind === "unexpected";

export function explain(failure: Failure): string {
  switch (failure.kind) {
    case "credentials":
      return "That password wasn't accepted. Use your Tapo app login. Capital letters matter, and devices lock themselves after several wrong tries.";
    case "locked":
      return "The device has locked itself after too many wrong passwords. Wait a while before you try again.";
    case "unsupported":
      return "The device is refusing local control. In the Tapo app, go to Me > Third-Party Services, switch Third-Party Compatibility off and on, then try again.";
    case "unknown":
      return "Lamplight can't control this type of device. It works with Tapo bulbs, light strips and plugs.";
    case "unexpected":
      return "The device answered, but Lamplight couldn't read the reply.";
    default:
      return `No answer. Check that it has power and is on the same Wi-Fi as this ${words.computer}.`;
  }
}
