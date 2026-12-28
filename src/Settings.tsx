import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "motion/react";
import { type FormEvent, type ReactNode, useEffect, useState } from "react";
import { AddDevice } from "./AddDevice";
import * as api from "./api";
import type { Failure, Home } from "./api";
import { CloseIcon, DeviceIcon, MinimizeIcon, PlusIcon } from "./icons";
import { LoginFields } from "./LoginFields";
import { isMac, words } from "./platform";
import { settle } from "./springs";
import { Trouble } from "./Trouble";
import { useHome } from "./useHome";

/** The main window: the devices, the login, and how the app starts. */
export function Settings() {
  const { home } = useHome();
  const [adding, setAdding] = useState(location.hash === "#add");

  useEffect(() => {
    const stop = listen("show-add", () => setAdding(true));
    return () => void stop.then((off) => off());
  }, []);

  // Stays open after the first device, so that more can be added.
  const empty = home?.devices.length === 0;
  useEffect(() => {
    if (empty) setAdding(true);
  }, [empty]);

  return (
    <main className="settings">
      <header className="titlebar" data-tauri-drag-region>
        <span data-tauri-drag-region>Lamplight settings</span>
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
        {home &&
          (adding || empty ? (
            <Page key="add" from={24}>
              <AddDevice home={home} onDone={empty ? undefined : () => setAdding(false)} />
            </Page>
          ) : (
            <Page key="options" from={-24}>
              <Options home={home} onAdd={() => setAdding(true)} />
            </Page>
          ))}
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

function Options({ home, onAdd }: { home: Home; onAdd: () => void }) {
  const [autostart, setAutostart] = useState(false);
  useEffect(() => void api.startsWithWindows().then(setAutostart), []);
  const rejected = home.devices.some(({ failure }) => failure?.kind === "credentials" || failure?.kind === "locked");

  return (
    <div className="page">
      <div className="section">
        <h1>Devices</h1>
        <button className="quiet" onClick={onAdd}>
          <PlusIcon />
          Add device
        </button>
      </div>
      <div className="card list">
        <AnimatePresence initial={false}>
          {home.devices.map((device) => (
            <motion.div className="fold" key={device.id} exit={{ height: 0, opacity: 0 }} transition={settle}>
              <div className="row">
                <DeviceIcon kind={device.kind} lit={!device.failure && !!device.on} />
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
      </div>

      {rejected && <SignIn email={home.email ?? ""} />}

      <div className="card list">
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
        <div className="row">
          <span>
            <b>{home.email}</b>
            <small>Signing out removes every device from this {words.computer}.</small>
          </span>
          <button className="secondary" onClick={() => void api.signOut()}>
            Sign out
          </button>
        </div>
      </div>

      <p className="fine">{words.find}</p>
    </div>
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
