import { AnimatePresence, motion } from "motion/react";
import { type ReactNode, useState } from "react";
import * as api from "./api";
import type { Device, Screen } from "./api";
import { DeviceIcon } from "./icons";
import { Slider } from "./Level";
import { follow, settle } from "./springs";
import type { Command } from "./useHome";

type Props = { device: Device; onSend: (command: Command) => void };

function status({ on, failure }: Device) {
  if (failure) return failure.kind === "credentials" ? "Sign in needed" : "Not available";
  if (on === null) return "Connecting…";
  return on ? "On" : "Off";
}

/** The round button that is white while the device is on. */
function Power({ device, onSend }: Props) {
  const usable = device.on !== null && !device.failure;
  const on = usable && !!device.on;
  return (
    <motion.button
      className="round"
      role="switch"
      aria-checked={on}
      aria-label={api.title(device)}
      title={on ? "Turn off" : "Turn on"}
      disabled={!usable}
      whileTap={{ scale: 0.9 }}
      transition={follow}
      onClick={() => onSend({ on: !on })}
    >
      <DeviceIcon kind={device.kind} />
    </motion.button>
  );
}

/** Says that a device does not answer, and why when it is clicked. */
function Trouble({ device, children }: { device: Device; children: ReactNode }) {
  const [open, setOpen] = useState(false);
  const failure = device.failure!;
  const retry = api.canRetry(failure);
  return (
    <div className="slab">
      <div className="line">
        {children}
        <button className="name" aria-expanded={open} onClick={() => setOpen(!open)}>
          <b>{api.title(device)}</b>
          <small>{status(device)}</small>
        </button>
        <button className="secondary" onClick={() => void (retry ? api.refreshDevice(device.id) : api.openSettings())}>
          {retry ? "Retry" : "Settings"}
        </button>
      </div>
      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            className="fold"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={settle}
          >
            <p className="why">{api.explain(failure)}</p>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}

export function LightSlab({ device, onSend }: Props) {
  const power = <Power device={device} onSend={onSend} />;
  if (device.failure) return <Trouble device={device}>{power}</Trouble>;
  const { on, brightness } = device;
  return (
    <div className="slab">
      <div className="line">
        {power}
        <b className="name">{api.title(device)}</b>
        <span className="value">{on && brightness !== null ? `${brightness}%` : status(device)}</span>
      </div>
      {brightness !== null && (
        <Slider
          name={api.title(device)}
          value={brightness}
          on={!!on}
          marks
          onChange={(value) => onSend({ brightness: value })}
        />
      )}
    </div>
  );
}

export function PlugTile({ device, onSend }: Props) {
  const power = <Power device={device} onSend={onSend} />;
  if (device.failure) return <Trouble device={device}>{power}</Trouble>;
  return (
    <div className="slab tile">
      {power}
      <span className="name">
        <b>{api.title(device)}</b>
        <small>{status(device)}</small>
      </span>
    </div>
  );
}

/** All screens share one slab. */
export const ScreenSlab = ({
  screens,
  onChange,
}: {
  screens: Screen[];
  onChange: (id: string, value: number) => void;
}) => (
  <div className="slab screens">
    {screens.map((screen) => (
      <div key={screen.id} className="screen">
        <div className="line">
          <DeviceIcon kind="screen" />
          <b className="name">{screen.name}</b>
          <span className="value">{screen.brightness}%</span>
        </div>
        <Slider name={screen.name} value={screen.brightness} onChange={(value) => onChange(screen.id, value)} />
      </div>
    ))}
  </div>
);
