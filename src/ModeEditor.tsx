import { motion } from "motion/react";
import { type ReactNode, useCallback, useEffect, useRef, useState } from "react";
import * as api from "./api";
import type { Look, Mode } from "./api";
import { BackIcon, MODE_ICONS, ModeIcon, PictureIcon, RestoreIcon } from "./icons";
import { Slider } from "./Level";
import { isMac, words } from "./platform";
import { follow } from "./springs";
import black from "./wallpapers/black.webp";
import ember from "./wallpapers/ember.webp";
import midnight from "./wallpapers/midnight.webp";

const PICTURES = [
  { value: "black", label: "Black", image: black },
  { value: "midnight", label: "Midnight", image: midnight },
  { value: "ember", label: "Ember", image: ember },
];
const LOOKS: { value: Look; label: string }[] = [
  { value: "keep", label: "Keep" },
  { value: "mine", label: "My own" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];
const NAMED = ["keep", "mine", ...PICTURES.map(({ value }) => value)];
/** Dragging a bar changes the mode many times a second. */
const SAVE_MS = 250;

/** What the mode does, in a few words. */
export function summary({ lights, screens, wallpaper, look }: Mode) {
  const picture = PICTURES.find(({ value }) => value === wallpaper);
  const parts = [
    lights !== null && (lights ? `Lights ${lights}%` : "Lights off"),
    screens !== null && `screens ${screens}%`,
    picture ? `${picture.label} wallpaper` : !NAMED.includes(wallpaper) && "your picture",
    look === "dark" && "dark look",
    look === "light" && "light look",
  ].filter((part) => part !== false);
  const text = parts.join(", ") || "Changes nothing yet";
  return text[0].toUpperCase() + text.slice(1);
}

type PartProps = { title: string; note: string; on: boolean; onSwitch: (on: boolean) => void; children: ReactNode };

/** One thing the mode can change, with a switch for whether it does. */
const Part = ({ title, note, on, onSwitch, children }: PartProps) => (
  <div className="slab">
    <label className="row">
      <span>
        <b>{title}</b>
        <small>{note}</small>
      </span>
      <input type="checkbox" role="switch" checked={on} onChange={(event) => onSwitch(event.target.checked)} />
    </label>
    {on && children}
  </div>
);

/** Changes one mode. Every change is saved by itself. */
export function ModeEditor({ mode, onDone }: { mode: Mode; onDone: () => void }) {
  const [draft, setDraft] = useState(mode);
  const unsaved = useRef<Mode | null>(null);
  const timer = useRef(0);

  const save = useCallback(async () => {
    clearTimeout(timer.current);
    const next = unsaved.current;
    unsaved.current = null;
    // A mode without a name could not be found again.
    if (next) await api.saveMode({ ...next, name: next.name.trim() || "Mode" });
  }, []);
  useEffect(() => () => void save(), [save]);

  const change = (part: Partial<Mode>) => {
    const next = { ...(unsaved.current ?? draft), ...part };
    unsaved.current = next;
    setDraft(next);
    clearTimeout(timer.current);
    timer.current = window.setTimeout(save, SAVE_MS);
  };
  const choose = async () => {
    const wallpaper = await api.choosePicture();
    if (wallpaper) change({ wallpaper });
  };
  const remove = () => {
    clearTimeout(timer.current);
    unsaved.current = null;
    onDone();
    void api.removeMode(mode.id);
  };
  const own = !NAMED.includes(draft.wallpaper);

  return (
    <div className="page">
      <div className="heading">
        <button className="icon" aria-label="Back" onClick={onDone}>
          <BackIcon />
        </button>
        <h1>Edit mode</h1>
        <button className="primary" onClick={() => void save().then(() => api.applyMode(mode.id))}>
          Try it
        </button>
      </div>

      <div className="slab">
        <div className="row">
          <input
            className="rename"
            aria-label="Name"
            value={draft.name}
            maxLength={16}
            onChange={(event) => change({ name: event.target.value })}
          />
        </div>
        <div className="icons">
          {Object.keys(MODE_ICONS).map((icon) => (
            <button
              key={icon}
              data-mode={icon}
              aria-label={icon}
              aria-pressed={draft.icon === icon}
              onClick={() => change({ icon })}
            >
              <ModeIcon name={icon} />
            </button>
          ))}
        </div>
      </div>

      <Part
        title="Lights"
        note={draft.lights === null ? "Stay as they are" : draft.lights ? `${draft.lights}%` : "Off"}
        on={draft.lights !== null}
        onSwitch={(on) => change({ lights: on ? 50 : null })}
      >
        <Slider name="the lights" marks min={0} value={draft.lights ?? 0} onChange={(lights) => change({ lights })} />
      </Part>
      <Part
        title="Screens"
        note={draft.screens === null ? "Stay as they are" : `${draft.screens}%`}
        on={draft.screens !== null}
        onSwitch={(on) => change({ screens: on ? 50 : null })}
      >
        <Slider name="the screens" marks value={draft.screens ?? 1} onChange={(screens) => change({ screens })} />
      </Part>
      <Part
        title="Wallpaper"
        note={
          { keep: "Stays as it is", mine: "The one you had before the modes" }[draft.wallpaper] ??
          (own ? draft.wallpaper.split(/[\\/]/).pop()! : "Included with Lamplight")
        }
        on={draft.wallpaper !== "keep"}
        onSwitch={(on) => change({ wallpaper: on ? "midnight" : "keep" })}
      >
        <div className="pictures">
          {PICTURES.map(({ value, label, image }) => (
            <button key={value} aria-pressed={draft.wallpaper === value} onClick={() => change({ wallpaper: value })}>
              <img src={image} alt="" />
              {label}
            </button>
          ))}
          <button aria-pressed={draft.wallpaper === "mine"} onClick={() => change({ wallpaper: "mine" })}>
            <span className="picture">
              <RestoreIcon />
            </span>
            My own
          </button>
          <button aria-pressed={own} onClick={() => void choose()}>
            <span className="picture">
              <PictureIcon />
            </span>
            Choose…
          </button>
        </div>
      </Part>

      <div className="slab">
        <div className="row">
          <span>
            <b>{isMac ? "Appearance" : "Windows theme"}</b>
            <small>My own is what your {words.computer} had before the modes</small>
          </span>
        </div>
        <div className="tabs">
          {LOOKS.map(({ value, label }) => (
            <button key={value} aria-pressed={draft.look === value} onClick={() => change({ look: value })}>
              {draft.look === value && <motion.i layoutId="look" transition={follow} />}
              <span>{label}</span>
            </button>
          ))}
        </div>
      </div>
      <button className="secondary danger" onClick={remove}>
        Delete this mode
      </button>
    </div>
  );
}
