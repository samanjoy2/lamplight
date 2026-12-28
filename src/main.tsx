import { getCurrentWindow } from "@tauri-apps/api/window";
import { MotionConfig } from "motion/react";
import { createRoot } from "react-dom/client";
import { Panel } from "./Panel";
import { isMac } from "./platform";
import { Settings } from "./Settings";
import "./styles.css";

document.documentElement.className = `${getCurrentWindow().label}-window ${isMac ? "mac" : "windows"}`;

// The browser's own menu and keys (reload, print, find) have no place in an app.
window.addEventListener("contextmenu", (event) => event.preventDefault());
window.addEventListener("keydown", (event) => {
  const key = event.key.toLowerCase();
  if (/^f(3|5|7)$/.test(key) || ((event.ctrlKey || event.metaKey) && ["r", "p", "f", "g", "j", "s", "u"].includes(key)))
    event.preventDefault();
});

createRoot(document.getElementById("root")!).render(
  <MotionConfig reducedMotion="user">
    {getCurrentWindow().label === "settings" ? <Settings /> : <Panel />}
  </MotionConfig>,
);
