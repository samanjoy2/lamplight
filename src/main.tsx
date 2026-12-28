import { getCurrentWindow } from "@tauri-apps/api/window";
import { MotionConfig } from "motion/react";
import { createRoot } from "react-dom/client";
import { Panel } from "./Panel";
import { isMac } from "./platform";
import { Settings } from "./Settings";
import "./styles.css";

document.documentElement.className = `${getCurrentWindow().label}-window ${isMac ? "mac" : "windows"}`;

createRoot(document.getElementById("root")!).render(
  <MotionConfig reducedMotion="user">
    {getCurrentWindow().label === "settings" ? <Settings /> : <Panel />}
  </MotionConfig>,
);
