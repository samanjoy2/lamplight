import { motion } from "motion/react";
import { follow } from "./springs";

export const PRESETS = [1, 25, 50, 75, 100];

type Props = {
  name: string;
  value: number;
  on?: boolean;
  /** The lowest value: 0 where the slider can also switch off. */
  min?: 0 | 1;
  /** Shows the five levels under the slider. */
  marks?: boolean;
  onChange: (value: number) => void;
};

/** A slim slider. Click or drag anywhere on it, or click a mark. */
export const Slider = ({ name, value, on = true, min = 1, marks = false, onChange }: Props) => (
  <div className="slider">
    <div className="track">
      <motion.div
        className="fill"
        initial={false}
        animate={{ width: on && value > 0 ? `max(8px, ${value}%)` : "0%" }}
        transition={follow}
      />
      <input
        type="range"
        min={min}
        max={100}
        value={value}
        aria-label={`Brightness of ${name}`}
        aria-valuetext={on && value > 0 ? `${value}%` : "Off"}
        onChange={(event) => onChange(Number(event.target.value))}
      />
    </div>
    {marks && (
      <div className="marks">
        {PRESETS.map((preset, index) => (
          <button
            key={preset}
            style={{ left: `${preset === 1 ? 0 : preset}%` }}
            title={`${preset}% (press ${index + 1})`}
            aria-pressed={on && value === preset}
            onClick={() => onChange(preset)}
          >
            {preset}
          </button>
        ))}
      </div>
    )}
  </div>
);
