import { motion } from "motion/react";
import type { Kind } from "./api";
import { pop } from "./springs";

type Props = { size?: number };

const BulbIcon = ({ size = 22 }: Props) => (
  <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
    <path
      fill="currentColor"
      d="M12 2a7 7 0 0 0-4.3 12.5c.8.65 1.3 1.5 1.3 2.5h6c0-1 .5-1.85 1.3-2.5A7 7 0 0 0 12 2ZM9 18.5h6v1a2.5 2.5 0 0 1-2.5 2.5h-1A2.5 2.5 0 0 1 9 19.5Z"
    />
  </svg>
);

const StripIcon = ({ size = 22 }: Props) => (
  <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
    <path
      fill="none"
      stroke="currentColor"
      strokeWidth="4"
      strokeLinecap="round"
      d="M4 5h12.5a3.5 3.5 0 0 1 0 7h-9a3.5 3.5 0 0 0 0 7H20"
    />
  </svg>
);

const PlugIcon = ({ size = 22 }: Props) => (
  <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true">
    <path
      fill="currentColor"
      d="M8 2a1.2 1.2 0 0 1 1.2 1.2V7h5.6V3.2a1.2 1.2 0 0 1 2.4 0V7h.8a1 1 0 0 1 1 1v3a7 7 0 0 1-5.7 6.9v2.9a1.3 1.3 0 0 1-2.6 0v-2.9A7 7 0 0 1 5 11V8a1 1 0 0 1 1-1h.8V3.2A1.2 1.2 0 0 1 8 2Z"
    />
  </svg>
);

const ICONS = { bulb: BulbIcon, strip: StripIcon, plug: PlugIcon };

/** The device's own icon on a tile that lights up with it. */
export function DeviceIcon({ kind, lit = false }: { kind: Kind; lit?: boolean }) {
  const Icon = ICONS[kind];
  return (
    <span className="tile" data-lit={lit}>
      {/* The icon gives a small jump when the device goes on. */}
      <motion.span key={String(lit)} initial={{ scale: lit ? 0.6 : 1 }} animate={{ scale: 1 }} transition={pop}>
        <Icon />
      </motion.span>
    </span>
  );
}

const Line = ({ size = 18, d }: Props & { d: string }) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="2"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
  >
    <path d={d} />
  </svg>
);

export const TuneIcon = () => <Line d="M4 7h8M20 7h0M16 4.5v5M20 7h-4M4 17h4M12 17h8M8 14.5v5" />;
export const MinimizeIcon = () => <Line size={14} d="M5 12h14" />;
export const CloseIcon = () => <Line size={14} d="M5 5l14 14M19 5L5 19" />;
export const PlusIcon = () => <Line size={16} d="M12 5v14M5 12h14" />;
export const BackIcon = () => <Line size={16} d="M15 5l-7 7 7 7" />;
