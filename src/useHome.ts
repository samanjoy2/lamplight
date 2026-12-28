import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import * as api from "./api";
import type { Device, Home } from "./api";

const REFRESH_MS = 10_000;
/** Reopening the panel this soon shows what it already knows. */
const FRESH_MS = 3_000;

export type Command = { on: boolean } | { brightness: number };

const preview = (device: Device, command: Command): Device =>
  "on" in command ? { ...device, on: command.on } : { ...device, on: true, brightness: command.brightness };

/** The devices as this window knows them, kept in step with the other window. */
export function useHome() {
  const [home, setHome] = useState<Home | null>(null);
  /** The newest command of each device that has not been answered yet. */
  const busy = useRef(new Map<string, Command>());
  const heard = useRef(0);

  const accept = useCallback((next: Home) => {
    // An answer to an older command must not move a slider back.
    const devices = next.devices.map((device) => {
      const command = busy.current.get(device.id);
      return command ? preview(device, command) : device;
    });
    setHome({ ...next, devices });
  }, []);

  // Shows the change at once and sends only the newest one, so dragging the
  // slider never queues up old values.
  const send = useCallback(
    async (id: string, command: Command) => {
      setHome(
        (now) =>
          now && {
            ...now,
            devices: now.devices.map((device) => (device.id === id ? preview(device, command) : device)),
          },
      );
      const running = busy.current.has(id);
      busy.current.set(id, command);
      if (running) return;
      for (;;) {
        const next = busy.current.get(id)!;
        await ("on" in next ? api.setPower(id, next.on) : api.setBrightness(id, next.brightness));
        if (busy.current.get(id) === next) break;
      }
      busy.current.delete(id);
      accept(await api.snapshot());
    },
    [accept],
  );

  useEffect(() => {
    void api.snapshot().then(accept);
    const stop = listen<Home>("home", (event) => {
      heard.current = Date.now();
      accept(event.payload);
    });
    return () => void stop.then((off) => off());
  }, [accept]);

  // Picks up changes made in the Tapo app or at the wall switch, but leaves
  // the devices alone while nobody is looking.
  useEffect(() => {
    let checking = false;
    const check = async () => {
      const fresh = Date.now() - heard.current < FRESH_MS;
      if (checking || fresh || busy.current.size || !document.hasFocus()) return;
      checking = true;
      await api.refresh();
      checking = false;
    };
    const timer = setInterval(check, REFRESH_MS);
    window.addEventListener("focus", check);
    return () => {
      clearInterval(timer);
      window.removeEventListener("focus", check);
    };
  }, []);

  return { home, send };
}
