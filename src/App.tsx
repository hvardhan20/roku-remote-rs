import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

const IP_STORAGE_KEY = "roku-remote:ip";

function Button({
  label,
  onClick,
  className = "",
}: {
  label: string;
  onClick: () => void;
  className?: string;
}) {
  return (
    <button
      onClick={onClick}
      className={`rounded-full bg-neutral-800 text-neutral-100 font-medium active:bg-neutral-600 active:scale-95 transition select-none ${className}`}
    >
      {label}
    </button>
  );
}

function App() {
  const [ip, setIp] = useState(
    () => localStorage.getItem(IP_STORAGE_KEY) ?? "",
  );
  const [status, setStatus] = useState<string | null>(null);
  const [found, setFound] = useState<string[]>([]);
  const [discovering, setDiscovering] = useState(false);

  useEffect(() => {
    localStorage.setItem(IP_STORAGE_KEY, ip);
  }, [ip]);

  async function press(key: string) {
    if (!ip) {
      setStatus("Set Roku IP first");
      return;
    }
    try {
      await invoke("roku_keypress", { ip, key });
      setStatus(null);
    } catch (err) {
      setStatus(String(err));
    }
  }

  async function discover() {
    setDiscovering(true);
    setStatus(null);
    setFound([]);
    try {
      const ips = await invoke<string[]>("discover_rokus");
      if (ips.length === 0) {
        setStatus("No Roku found on network");
      } else if (ips.length === 1) {
        setIp(ips[0]);
      } else {
        setFound(ips);
      }
    } catch (err) {
      setStatus(String(err));
    } finally {
      setDiscovering(false);
    }
  }

  return (
    <main className="min-h-screen bg-neutral-950 text-neutral-100 flex flex-col items-center gap-6 p-6">
      <div className="w-full flex gap-2">
        <input
          value={ip}
          onChange={(e) => setIp(e.currentTarget.value)}
          placeholder="Roku IP address"
          className="flex-1 rounded-lg bg-neutral-900 border border-neutral-700 px-3 py-2 text-center text-sm"
        />
        <button
          onClick={discover}
          disabled={discovering}
          className="rounded-lg bg-neutral-800 px-3 py-2 text-sm disabled:opacity-50"
        >
          {discovering ? "…" : "Find"}
        </button>
      </div>

      {found.length > 1 && (
        <div className="w-full flex flex-col gap-1 -mt-4">
          {found.map((candidate) => (
            <button
              key={candidate}
              onClick={() => {
                setIp(candidate);
                setFound([]);
              }}
              className="w-full rounded-lg bg-neutral-900 border border-neutral-700 px-3 py-2 text-sm text-left"
            >
              {candidate}
            </button>
          ))}
        </div>
      )}

      <div className="flex gap-4">
        <Button label="Power" onClick={() => press("PowerOff")} className="w-20 h-10 text-sm" />
        <Button label="Home" onClick={() => press("Home")} className="w-20 h-10 text-sm" />
      </div>

      <div className="flex gap-4">
        <Button label="Back" onClick={() => press("Back")} className="w-20 h-10 text-sm" />
        <Button label="Info" onClick={() => press("Info")} className="w-20 h-10 text-sm" />
      </div>

      <div className="grid grid-cols-3 grid-rows-3 gap-2 w-48 h-48">
        <div />
        <Button label="▲" onClick={() => press("Up")} className="w-full h-full" />
        <div />
        <Button label="◀" onClick={() => press("Left")} className="w-full h-full" />
        <Button label="OK" onClick={() => press("Select")} className="w-full h-full bg-neutral-100 text-neutral-900" />
        <Button label="▶" onClick={() => press("Right")} className="w-full h-full" />
        <div />
        <Button label="▼" onClick={() => press("Down")} className="w-full h-full" />
        <div />
      </div>

      <div className="flex gap-4">
        <Button label="Rev" onClick={() => press("Rev")} className="w-16 h-10 text-sm" />
        <Button label="Play" onClick={() => press("Play")} className="w-16 h-10 text-sm" />
        <Button label="Fwd" onClick={() => press("Fwd")} className="w-16 h-10 text-sm" />
      </div>

      <div className="flex gap-4">
        <Button label="Replay" onClick={() => press("InstantReplay")} className="w-20 h-10 text-sm" />
        <Button label="Search" onClick={() => press("Search")} className="w-20 h-10 text-sm" />
      </div>

      <div className="flex gap-4">
        <Button label="Vol −" onClick={() => press("VolumeDown")} className="w-16 h-10 text-sm" />
        <Button label="Mute" onClick={() => press("VolumeMute")} className="w-16 h-10 text-sm" />
        <Button label="Vol +" onClick={() => press("VolumeUp")} className="w-16 h-10 text-sm" />
      </div>

      {status && <p className="text-sm text-red-400">{status}</p>}
    </main>
  );
}

export default App;
