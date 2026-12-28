import type { ReactNode } from "react";
import type { Kind } from "./api";

type Props = { size?: number; children: ReactNode };

/** All icons share one grid, one line width and round ends. */
const Icon = ({ size = 20, children }: Props) => (
  <svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    strokeWidth="1.8"
    strokeLinecap="round"
    strokeLinejoin="round"
    aria-hidden="true"
  >
    {children}
  </svg>
);

const DEVICES: Record<Kind | "screen", ReactNode> = {
  bulb: (
    <path d="M9.5 18h5M10.5 21h3M12 3a6 6 0 0 0-3.7 10.7c.7.6 1.2 1.3 1.2 2.3h5c0-1 .5-1.7 1.2-2.3A6 6 0 0 0 12 3Z" />
  ),
  strip: <path d="M4 6h12a3 3 0 0 1 0 6H8a3 3 0 0 0 0 6h12" />,
  plug: <path d="M9 3v5M15 3v5M6.5 8h11v3.5a5.5 5.5 0 0 1-11 0ZM12 17v4" />,
  screen: (
    <path d="M5 4.5h14A1.5 1.5 0 0 1 20.5 6v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 15V6A1.5 1.5 0 0 1 5 4.5ZM12 16.5V20M8.5 20h7" />
  ),
};

export const DeviceIcon = ({ kind }: { kind: Kind | "screen" }) => <Icon>{DEVICES[kind]}</Icon>;

export const MODE_ICONS: Record<string, ReactNode> = {
  day: (
    <>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.6 5.6l1.1 1.1M17.3 17.3l1.1 1.1M5.6 18.4l1.1-1.1M17.3 6.7l1.1-1.1" />
    </>
  ),
  work: <path d="M6 5h12a1 1 0 0 1 1 1v9H5V6a1 1 0 0 1 1-1ZM3 18.5h18" />,
  movie: (
    <path d="M5 5h14a1.5 1.5 0 0 1 1.5 1.5v11A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.5-1.5v-11A1.5 1.5 0 0 1 5 5ZM10 9l5 3-5 3Z" />
  ),
  night: <path d="M20 14.2A8 8 0 0 1 9.8 4 8 8 0 1 0 20 14.2Z" />,
  read: <path d="M12 6.5C10 5 7 4.5 4 5v13c3-.5 6 0 8 1.5 2-1.5 5-2 8-1.5V5c-3-.5-6 0-8 1.5ZM12 6.5v13" />,
  game: (
    <path d="M8 7h8a5 5 0 0 1 5 5v2.5a2.5 2.5 0 0 1-4.5 1.5L15.5 15h-7l-1 1A2.5 2.5 0 0 1 3 14.5V12a5 5 0 0 1 5-5ZM8.5 9.8v3M7 11.3h3M15.8 11.3h.01" />
  ),
  star: <path d="m12 4 2.4 5 5.5.7-4 3.8 1 5.5-4.9-2.7L7.1 19l1-5.5-4-3.8 5.5-.7Z" />,
};

export const ModeIcon = ({ name }: { name: string }) => <Icon>{MODE_ICONS[name] ?? MODE_ICONS.star}</Icon>;

const line = (d: string, size: number) => () => (
  <Icon size={size}>
    <path d={d} />
  </Icon>
);
export const TuneIcon = line("M4 8h8M18 8h2M4 16h2M12 16h8M15 5.5v5M9 13.5v5", 18);
export const MinimizeIcon = line("M5 12h14", 15);
export const CloseIcon = line("M6 6l12 12M18 6 6 18", 15);
export const PlusIcon = line("M12 5v14M5 12h14", 16);
export const BackIcon = line("m14.5 5-7 7 7 7", 18);
export const NextIcon = line("m9.5 5 7 7-7 7", 16);
export const RestoreIcon = line("M4 5v5h5M4.6 10a8 8 0 1 1-.6 4", 20);
export const PictureIcon = line("M5 5h14v14H5ZM5 16l4-4 3 3 3-4 4 4M9 8.5h.01", 20);
