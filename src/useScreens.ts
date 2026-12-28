import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import * as api from "./api";
import type { Modes, Screen } from "./api";
import { Latest } from "./latest";

/** Opening the panel again this soon shows what it already knows. */
const FRESH_MS = 5_000;

export function useScreens() {
  const [screens, setScreens] = useState<Screen[]>([]);
  const busy = useRef(new Latest<number>());
  const asked = useRef(0);

  // An answer to an older command must not move a slider back.
  const accept = useCallback(
    (next: Screen[]) =>
      setScreens(next.map((screen) => ({ ...screen, brightness: busy.current.get(screen.id) ?? screen.brightness }))),
    [],
  );

  const setScreen = useCallback(
    async (id: string, brightness: number) => {
      setScreens((now) => now.map((screen) => (screen.id === id ? { ...screen, brightness } : screen)));
      if (await busy.current.run(id, brightness, (value) => api.setScreen(id, value))) accept(await api.screens());
    },
    [accept],
  );

  useEffect(() => {
    void api.screens().then(accept);
    const stop = listen<Screen[]>("screens", (event) => accept(event.payload));
    // Someone may have used the buttons on the monitor.
    const check = () => {
      if (busy.current.size || Date.now() - asked.current < FRESH_MS) return;
      asked.current = Date.now();
      void api.refreshScreens();
    };
    window.addEventListener("focus", check);
    return () => {
      window.removeEventListener("focus", check);
      void stop.then((off) => off());
    };
  }, [accept]);

  return { screens, setScreen };
}

export function useModes() {
  const [modes, setModes] = useState<Modes>({ modes: [], active: null });
  useEffect(() => {
    void api.modes().then(setModes);
    const stop = listen<Modes>("modes", (event) => setModes(event.payload));
    return () => void stop.then((off) => off());
  }, []);
  return modes;
}
