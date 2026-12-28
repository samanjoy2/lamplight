import { listen } from "@tauri-apps/api/event";
import { motion, useAnimate } from "motion/react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import * as api from "./api";
import { ModeIcon, PlusIcon, TuneIcon } from "./icons";
import { PRESETS } from "./Level";
import { isMac } from "./platform";
import { arrive, follow } from "./springs";
import { LightSlab, PlugTile, ScreenSlab } from "./Slabs";
import { type Command, useHome } from "./useHome";
import { useModes, useScreens } from "./useScreens";

/** Taller than this, the panel scrolls. */
const MAX_HEIGHT = Math.min(800, screen.availHeight - 24);
/** How long a card takes to close. */
const CLOSING_MS = 260;

/** The small window that opens at the tray icon. */
export function Panel() {
  const { home, send } = useHome();
  const { screens, setScreen } = useScreens();
  const { modes, active } = useModes();
  const [used, setUsed] = useState<string | null>(null);
  const [long, setLong] = useState(false);
  const content = useRef<HTMLDivElement>(null);
  const [stage, animate] = useAnimate<HTMLDivElement>();

  const devices = home?.devices ?? [];
  const lights = devices.filter((device) => device.kind !== "plug");
  const plugs = devices.filter((device) => device.kind === "plug");
  // The number keys go to the device that was used last.
  const open = [...devices, ...screens].some(({ id }) => id === used) ? used : (lights[0] ?? screens[0])?.id;
  const command = (id: string) => (next: Command) => {
    setUsed(id);
    void send(id, next);
  };

  useLayoutEffect(() => {
    let height = 0;
    let timer = 0;
    // Grows at once, so nothing is cut off, but shrinks only after a card has
    // closed. Swapping two open cards then never moves the window.
    const observer = new ResizeObserver(() => {
      clearTimeout(timer);
      const full = Math.ceil(content.current!.offsetHeight);
      const next = Math.min(MAX_HEIGHT, full);
      const fit = () => {
        height = next;
        setLong(full > MAX_HEIGHT);
        void api.resizePanel(next);
      };
      if (next > height || full > MAX_HEIGHT) fit();
      else if (next < height) timer = window.setTimeout(fit, CLOSING_MS);
    });
    observer.observe(content.current!);
    return () => {
      clearTimeout(timer);
      observer.disconnect();
    };
  }, []);

  // Clears the panel while it is hidden, so that opening it never shows a
  // finished picture for a moment before the animation starts.
  useEffect(() => {
    const hidden = listen("panel-hidden", () => {
      void animate(stage.current, { opacity: 0 }, { duration: 0 });
    });
    const shown = listen("panel-shown", () => {
      void animate(stage.current, { opacity: [0, 1], y: [isMac ? -8 : 8, 0] }, arrive);
    });
    return () => {
      void hidden.then((off) => off());
      void shown.then((off) => off());
    };
  }, [animate, stage]);

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.altKey || event.metaKey || event.repeat) return;
      if (event.key === "Escape") void api.closePanel();
      const preset = PRESETS[Number(event.key) - 1];
      const device = home?.devices.find(({ id }) => id === open);
      if (device) {
        if (device.failure || device.on === null) return;
        if (event.key === "0") void send(device.id, { on: !device.on });
        if (preset && device.brightness !== null) void send(device.id, { brightness: preset });
      } else if (open && preset) void setScreen(open, preset);
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, [home, open, send, setScreen]);

  return (
    <main className="panel" data-long={long}>
      <div ref={stage}>
        <div ref={content} className="content">
          {modes.length > 0 && (
            <div className="slab modes" role="group" aria-label="Modes">
              {modes.map((mode) => (
                <button
                  key={mode.id}
                  data-mode={mode.icon}
                  aria-pressed={mode.id === active}
                  onClick={() => void api.applyMode(mode.id)}
                >
                  <motion.span className="round" whileTap={{ scale: 0.9 }} transition={follow}>
                    <ModeIcon name={mode.icon} />
                  </motion.span>
                  {mode.name}
                </button>
              ))}
            </div>
          )}
          {lights.map((device) => (
            <LightSlab key={device.id} device={device} onSend={command(device.id)} />
          ))}
          {screens.length > 0 && (
            <ScreenSlab
              screens={screens}
              onChange={(id, value) => {
                setUsed(id);
                void setScreen(id, value);
              }}
            />
          )}
          {plugs.length > 0 && (
            <div className="plugs">
              {plugs.map((device) => (
                <PlugTile key={device.id} device={device} onSend={command(device.id)} />
              ))}
            </div>
          )}
          <footer>
            {home && !devices.length ? (
              <button className="quiet" onClick={() => void api.openSettings(true)}>
                <PlusIcon />
                Add your Tapo lights
              </button>
            ) : (
              <button
                className="icon"
                aria-label="Add device"
                title="Add device"
                onClick={() => void api.openSettings(true)}
              >
                <PlusIcon />
              </button>
            )}
            <button className="icon" aria-label="Settings" title="Settings" onClick={() => void api.openSettings()}>
              <TuneIcon />
            </button>
          </footer>
        </div>
      </div>
    </main>
  );
}
