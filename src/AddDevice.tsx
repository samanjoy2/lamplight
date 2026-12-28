import { listen } from "@tauri-apps/api/event";
import { motion } from "motion/react";
import { type FormEvent, useCallback, useEffect, useState } from "react";
import * as api from "./api";
import type { Failure, Found, Home } from "./api";
import { BackIcon, DeviceIcon } from "./icons";
import { LoginFields } from "./LoginFields";
import { settle } from "./springs";
import { Trouble } from "./Trouble";

type Props = { home: Home; onDone?: () => void };

/** Finds devices on the network and adds the ones the user picks. */
export function AddDevice({ home, onDone }: Props) {
  const [found, setFound] = useState<Found[]>([]);
  const [searching, setSearching] = useState(false);
  const [account, setAccount] = useState({ email: "", password: "" });
  const [address, setAddress] = useState("");
  const [adding, setAdding] = useState<string | null>(null);
  const [failure, setFailure] = useState<Failure | null>(null);

  const search = useCallback(async () => {
    setSearching(true);
    await api.discover();
    setSearching(false);
  }, []);

  useEffect(() => {
    const stop = listen<Found>("found", ({ payload }) =>
      setFound((now) => [...now.filter((device) => device.mac !== payload.mac), payload]),
    );
    void stop.then(search);
    return () => void stop.then((off) => off());
  }, [search]);

  // One form, so that Add checks the login fields first when they are shown.
  const submit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const button = (event.nativeEvent as SubmitEvent).submitter as HTMLButtonElement;
    const ip = button.value || address.trim();
    if (!ip) return;
    setAdding(ip);
    setFailure(null);
    try {
      await api.addDevice(ip, home.email ? null : { ...account, email: account.email.trim() });
      setAddress("");
    } catch (error) {
      setFailure(error as Failure);
    }
    setAdding(null);
  };

  const added = (device: Found) => home.devices.some(({ mac, ip }) => mac === device.mac || ip === device.ip);

  return (
    <form className="page" onSubmit={submit}>
      <div className="heading">
        {onDone && (
          <button type="button" className="icon" aria-label="Back" onClick={onDone}>
            <BackIcon />
          </button>
        )}
        <h1>Add a device</h1>
      </div>

      {!home.email && (
        <>
          <p className="hint">Sign in once with your Tapo app login. It works for all your devices.</p>
          <LoginFields account={account} onChange={setAccount} />
        </>
      )}

      <div className="section">
        <h2>On your Wi-Fi</h2>
        <button type="button" className="quiet" disabled={searching} onClick={() => void search()}>
          {searching ? "Searching…" : "Search again"}
        </button>
      </div>
      <div className="card list">
        {found.map((device) => (
          <motion.div
            className="row"
            key={device.mac}
            initial={{ opacity: 0, y: 8 }}
            animate={{ opacity: 1, y: 0 }}
            transition={settle}
          >
            <DeviceIcon kind={device.kind} />
            <span>
              <b>{api.TYPES[device.kind]}</b>
              <small>
                Tapo {device.model}, {device.ip}
              </small>
            </span>
            {added(device) ? (
              <small className="done">Added</small>
            ) : (
              <button className="primary" value={device.ip} disabled={adding !== null}>
                {adding === device.ip ? "Adding…" : "Add"}
              </button>
            )}
          </motion.div>
        ))}
        {!found.length && (
          <p className="none">
            {searching
              ? "Looking for bulbs, light strips and plugs…"
              : "Nothing found. Check that the device has power and is on this Wi-Fi."}
          </p>
        )}
      </div>
      {failure && <Trouble failure={failure} />}

      <label>
        Or type its address
        <span className="inline">
          <input
            value={address}
            onChange={(event) => setAddress(event.target.value)}
            placeholder="192.168.0.10"
            spellCheck={false}
          />
          <button className="secondary" disabled={!address.trim() || adding !== null}>
            Add
          </button>
        </span>
      </label>
    </form>
  );
}
