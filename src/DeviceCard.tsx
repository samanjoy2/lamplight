import { AnimatePresence, motion } from "motion/react";
import type { ReactNode } from "react";
import * as api from "./api";
import type { Device } from "./api";
import { DeviceIcon } from "./icons";
import { follow, settle } from "./springs";
import type { Command } from "./useHome";

export const PRESETS = [1, 25, 50, 75, 100];

type Props = { device: Device; open: boolean; onOpen: () => void; onSend: (command: Command) => void };

function status({ on, brightness, failure }: Device) {
  if (failure) return failure.kind === "credentials" ? "Sign in needed" : "Not available";
  if (on === null) return "Connecting…";
  if (!on) return "Off";
  return brightness === null ? "On" : `${brightness}%`;
}

/** A part of the card that slides open and shut. */
const Fold = ({ children }: { children: ReactNode }) => (
  <motion.div
    className="fold"
    initial={{ height: 0, opacity: 0 }}
    animate={{ height: "auto", opacity: 1 }}
    exit={{ height: 0, opacity: 0 }}
    transition={settle}
  >
    {children}
  </motion.div>
);

export function DeviceCard({ device, open, onOpen, onSend }: Props) {
  const { on, brightness, failure } = device;
  const usable = on !== null && !failure;
  const lit = usable && on;

  return (
    <section className="card device">
      <div className="row">
        <button className="who" aria-expanded={open} onClick={onOpen}>
          <DeviceIcon kind={device.kind} lit={lit} />
          <span>
            <b>{api.title(device)}</b>
            <small>{status(device)}</small>
          </span>
        </button>
        {usable && (
          <input
            type="checkbox"
            role="switch"
            aria-label={api.title(device)}
            checked={on}
            onChange={(event) => onSend({ on: event.target.checked })}
          />
        )}
      </div>

      <AnimatePresence initial={false}>
        {open && usable && brightness !== null && (
          <Fold key="light">
            <div className="bar">
              <motion.div
                className="fill"
                initial={false}
                animate={{ width: on ? `${brightness}%` : "0%" }}
                transition={follow}
              />
              <input
                type="range"
                min={1}
                max={100}
                value={brightness}
                aria-label={`Brightness of ${api.title(device)}`}
                aria-valuetext={status(device)}
                onChange={(event) => onSend({ brightness: Number(event.target.value) })}
              />
            </div>
            <div className="presets">
              {PRESETS.map((preset, index) => {
                const active = on && brightness === preset;
                return (
                  <motion.button
                    key={preset}
                    title={`Press ${index + 1}`}
                    aria-pressed={active}
                    whileTap={{ scale: 0.94 }}
                    transition={follow}
                    onClick={() => onSend({ brightness: preset })}
                  >
                    {active && <motion.i layoutId={`level-${device.id}`} transition={follow} />}
                    <span>{preset}%</span>
                  </motion.button>
                );
              })}
            </div>
          </Fold>
        )}

        {open && failure && (
          <Fold key="trouble">
            <div className="trouble" role="status">
              <p>{api.explain(failure)}</p>
              {api.canRetry(failure) ? (
                <button className="secondary" onClick={() => void api.refreshDevice(device.id)}>
                  Try again
                </button>
              ) : (
                <button className="secondary" onClick={() => void api.openSettings()}>
                  Open settings
                </button>
              )}
            </div>
          </Fold>
        )}
      </AnimatePresence>
    </section>
  );
}
