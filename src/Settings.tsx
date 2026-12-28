import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "motion/react";
import { type FormEvent, type ReactNode, useEffect, useState } from "react";
import { AddDevice } from "./AddDevice";
import * as api from "./api";
import type { Failure, Home, Mode, Screen } from "./api";
import { CloseIcon, DeviceIcon, MinimizeIcon, ModeIcon, NextIcon, PlusIcon } from "./icons";
import { LoginFields } from "./LoginFields";
import { ModeEditor, summary } from "./ModeEditor";
import { isMac, words } from "./platform";
import { follow, settle } from "./springs";
import { Trouble } from "./Trouble";
import { useHome } from "./useHome";
import { useModes, useScreens } from "./useScreens";

type Tab = "devices" | "modes" | "general";
const TABS: { id: Tab; label: string }[] = [
  { id: "devices", label: "Devices" },
  { id: "modes", label: "Modes" },
  { id: "general", label: "General" },
];

/** The main window: the devices, the modes, and how the app starts. */
export function Settings() {
  const { home } = useHome();
  const { screens } = useScreens();
  const { modes } = useModes();
  const [tab, setTab] = useState<Tab>("devices");
  const [adding, setAdding] = useState(location.hash === "#add");
  const [editing, setEditing] = useState<string | null>(null);

  useEffect(() => {
    const stop = listen("show-add", () => setAdding(true));
    return () => void stop.then((off) => off());
  }, []);

  // Stays open after the first device, so that more can be added.
  const empty = home?.devices.length === 0;
  useEffect(() => {
    if (empty) setAdding(true);
  }, [empty]);

  const mode = modes.find(({ id }) => id === editing);
  const create = async () => {
    const id = crypto.randomUUID();
    await api.saveMode({
      id,
      name: "New mode",
      icon: "star",
      lights: null,
      screens: null,
      wallpaper: "keep",
      look: "keep",
    });
    setEditing(id);
  };

  let page: ReactNode;
  if (adding && home) {
    page = (
      <Page key="add" from={20}>
        <AddDevice home={home} onDone={() => setAdding(false)} />
      </Page>
    );
  } else if (mode) {
    page = (
      <Page key={mode.id} from={20}>
        <ModeEditor mode={mode} onDone={() => setEditing(null)} />
      </Page>
    );
  } else if (home) {
    page = (
      <Page key="tabs" from={-20}>
        <div className="page">
          <div className="tabs" role="tablist">
            {TABS.map(({ id, label }) => (
              <button key={id} role="tab" aria-selected={tab === id} onClick={() => setTab(id)}>
                {tab === id && <motion.i layoutId="tab" transition={follow} />}
                <span>{label}</span>
              </button>
            ))}
          </div>
          {tab === "devices" && <Devices home={home} screens={screens} onAdd={() => setAdding(true)} />}
          {tab === "modes" && <ModeList modes={modes} onEdit={setEditing} onAdd={() => void create()} />}
          {tab === "general" && <General home={home} />}
        </div>
      </Page>
    );
  }

  // Windows turns the glass into plain grey while another window is in use.
  const [focused, setFocused] = useState(true);
  useEffect(() => {
    const update = () => setFocused(document.hasFocus());
    window.addEventListener("focus", update);
    window.addEventListener("blur", update);
    return () => {
      window.removeEventListener("focus", update);
      window.removeEventListener("blur", update);
    };
  }, []);

  return (
    <main className="settings" data-focused={focused}>
      <header className="titlebar" data-tauri-drag-region>
        <span data-tauri-drag-region>Lamplight</span>
        {!isMac && (
          <>
            <button className="window" aria-label="Minimize" onClick={() => void getCurrentWindow().minimize()}>
              <MinimizeIcon />
            </button>
            <button className="window" aria-label="Close" onClick={() => void getCurrentWindow().close()}>
              <CloseIcon />
            </button>
          </>
        )}
      </header>
      <AnimatePresence mode="wait" initial={false}>
        {page}
      </AnimatePresence>
    </main>
  );
}

/** A page that slides in from its own side, as in the Mac's settings. */
const Page = ({ from, children }: { from: number; children: ReactNode }) => (
  <motion.div
    className="slide"
    initial={{ x: from, opacity: 0 }}
    animate={{ x: 0, opacity: 1 }}
    exit={{ x: from, opacity: 0, transition: { duration: 0.12 } }}
    transition={settle}
  >
    {children}
  </motion.div>
);

const METHODS: Record<Screen["method"], string> = {
  builtIn: "Real brightness",
  cable: "Real brightness, through the cable",
  overlay: "Darkens the picture only",
};

function Devices({ home, screens, onAdd }: { home: Home; screens: Screen[]; onAdd: () => void }) {
  const rejected = home.devices.some(({ failure }) => failure?.kind === "credentials" || failure?.kind === "locked");
  return (
    <>
      <div className="section">
        <h2>Lights and plugs</h2>
        <button className="quiet" onClick={onAdd}>
          <PlusIcon />
          Add device
        </button>
      </div>
      <div className="slab list">
        <AnimatePresence initial={false}>
          {home.devices.map((device) => (
            <motion.div className="fold" key={device.id} exit={{ height: 0, opacity: 0 }} transition={settle}>
              <div className="row">
                <span className={`round ${!device.failure && device.on ? "on" : ""}`}>
                  <DeviceIcon kind={device.kind} />
                </span>
                <span>
                  <b>{api.title(device)}</b>
                  <small>
                    {api.TYPES[device.kind]} {device.model}, {device.failure ? "not available" : device.ip}
                  </small>
                </span>
                <button
                  className="secondary"
                  aria-label={`Remove ${api.title(device)}`}
                  onClick={() => void api.removeDevice(device.id)}
                >
                  Remove
                </button>
              </div>
            </motion.div>
          ))}
        </AnimatePresence>
        {!home.devices.length && <p className="none">No devices yet.</p>}
      </div>
      {rejected && <SignIn email={home.email ?? ""} />}

      {screens.length > 0 && (
        <>
          <div className="section">
            <h2>Screens</h2>
          </div>
          <div className="slab list">
            {screens.map((screen) => (
              <div className="row" key={screen.id}>
                <span className="round">
                  <DeviceIcon kind="screen" />
                </span>
                <span>
                  <b>{screen.name}</b>
                  <small>{METHODS[screen.method]}</small>
                </span>
              </div>
            ))}
          </div>
          {!isMac && screens.some(({ method }) => method === "overlay") && (
            <p className="hint">
              For real brightness on a monitor that only darkens, look for DDC/CI in the monitor's own menu and turn it
              on.
            </p>
          )}
        </>
      )}
    </>
  );
}

const ModeList = ({ modes, onEdit, onAdd }: { modes: Mode[]; onEdit: (id: string) => void; onAdd: () => void }) => (
  <>
    <div className="section">
      <h2>One click for everything</h2>
      <button className="quiet" onClick={onAdd}>
        <PlusIcon />
        New mode
      </button>
    </div>
    <div className="slab list">
      {modes.map((mode) => (
        <button className="row" key={mode.id} onClick={() => onEdit(mode.id)}>
          <span className="round">
            <ModeIcon name={mode.icon} />
          </span>
          <span>
            <b>{mode.name}</b>
            <small>{summary(mode)}</small>
          </span>
          <NextIcon />
        </button>
      ))}
      {!modes.length && <p className="none">No modes yet.</p>}
    </div>
  </>
);

function General({ home }: { home: Home }) {
  const [autostart, setAutostart] = useState(false);
  useEffect(() => void api.startsWithWindows().then(setAutostart), []);
  return (
    <>
      <div className="slab list">
        <label className="row">
          <span>
            <b>{words.startup}</b>
            <small>{words.waits}</small>
          </span>
          <input
            type="checkbox"
            role="switch"
            checked={autostart}
            onChange={(event) => void api.startWithWindows(event.target.checked).then(setAutostart)}
          />
        </label>
        {home.email && (
          <div className="row">
            <span>
              <b>{home.email}</b>
              <small>Signing out removes every device.</small>
            </span>
            <button className="secondary" onClick={() => void api.signOut()}>
              Sign out
            </button>
          </div>
        )}
      </div>
      <p className="hint">{words.find}</p>
    </>
  );
}

function SignIn({ email }: { email: string }) {
  const [account, setAccount] = useState({ email, password: "" });
  const [busy, setBusy] = useState(false);
  const [failure, setFailure] = useState<Failure | null>(null);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setFailure(null);
    try {
      await api.signIn({ ...account, email: account.email.trim() });
    } catch (error) {
      setFailure(error as Failure);
    }
    setBusy(false);
  };

  return (
    <form className="signin" onSubmit={submit}>
      <h2>Sign in again</h2>
      <p className="hint">Your devices turned down the saved password.</p>
      <LoginFields account={account} onChange={setAccount} />
      {failure && <Trouble failure={failure} />}
      <button className="primary" disabled={busy}>
        {busy ? "Signing in…" : "Sign in"}
      </button>
    </form>
  );
}
