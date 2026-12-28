import { listen } from "@tauri-apps/api/event";
import { motion, useAnimate } from "motion/react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import * as api from "./api";
import { DeviceCard, PRESETS } from "./DeviceCard";
import { PlusIcon, TuneIcon } from "./icons";
import { isMac } from "./platform";
import { pop } from "./springs";
import { useHome } from "./useHome";

/** Taller than this, the list of devices scrolls. */
const MAX_HEIGHT = 560;
/** How long a card takes to close. */
const CLOSING_MS = 260;

/** The small window that opens at the tray icon. */
export function Panel() {
  const { home, send } = useHome();
  const [chosen, setChosen] = useState<string | null>(null);
  const content = useRef<HTMLDivElement>(null);
  const [stage, animate] = useAnimate<HTMLDivElement>();

  const devices = home?.devices ?? [];
  // One card is open at a time, so the panel stays small.
  const open = devices.find((device) => device.id === chosen) ?? devices[0];

  useLayoutEffect(() => {
    let height = 0;
    let timer = 0;
    // Grows at once, so nothing is cut off, but shrinks only after a card has
    // closed. Swapping two open cards then never moves the window.
    const observer = new ResizeObserver(() => {
      clearTimeout(timer);
      const next = Math.min(MAX_HEIGHT, Math.ceil(content.current!.offsetHeight));
      const fit = () => {
        height = next;
        void api.resizePanel(next);
      };
      if (next > height) fit();
      else if (next < height) timer = window.setTimeout(fit, CLOSING_MS);
    });
    observer.observe(content.current!);
    return () => {
      clearTimeout(timer);
      observer.disconnect();
    };
  }, []);

  // Grows out of the icon it was opened from, like a Mac menu bar panel.
  useEffect(() => {
    const stop = listen("panel-shown", () => {
      void animate(stage.current, { opacity: [0, 1], scale: [0.92, 1], y: [isMac ? -14 : 14, 0] }, pop);
    });
    return () => void stop.then((off) => off());
  }, [animate, stage]);

  useEffect(() => {
    const press = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.altKey || event.metaKey || event.repeat) return;
      if (event.key === "Escape") void api.closePanel();
      if (!open || open.failure || open.on === null) return;
      if (event.key === "0") void send(open.id, { on: !open.on });
      const preset = PRESETS[Number(event.key) - 1];
      if (preset && open.brightness !== null) void send(open.id, { brightness: preset });
    };
    window.addEventListener("keydown", press);
    return () => window.removeEventListener("keydown", press);
  }, [open, send]);

  return (
    <main className="panel">
      <div ref={stage} className="stage">
        <div ref={content} className="content">
          {devices.map((device) => (
            <DeviceCard
              key={device.id}
              device={device}
              open={device === open}
              onOpen={() => setChosen(device.id)}
              onSend={(command) => void send(device.id, command)}
            />
          ))}
          {home && !devices.length && (
            <div className="card empty">
              <h2>No devices yet</h2>
              <p>Add your Tapo bulbs, light strips and plugs to control them from here.</p>
            </div>
          )}
          <footer>
            <button className="quiet" onClick={() => void api.openSettings(true)}>
              <PlusIcon />
              Add device
            </button>
            <motion.button
              whileTap={{ scale: 0.88 }}
              className="icon"
              aria-label="Settings"
              title="Settings"
              onClick={() => void api.openSettings()}
            >
              <TuneIcon />
            </motion.button>
          </footer>
        </div>
      </div>
    </main>
  );
}
