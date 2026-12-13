import { useEffect, useRef, useState } from "react";

// Standard Gamepad mapping (Xbox/PS/Switch Pro over Bluetooth on macOS) -> Roku ECP keys.
// Index = Gamepad.buttons[i].
const BUTTON_MAP: Record<number, string> = {
  0: "Select", // A / Cross
  1: "Back", // B / Circle
  2: "Play", // X / Square (play/pause toggle)
  3: "Info", // Y / Triangle
  4: "Rev", // LB
  5: "Fwd", // RB
  6: "VolumeDown", // LT (Roku TVs only)
  7: "VolumeUp", // RT (Roku TVs only)
  8: "InstantReplay", // View / Select
  9: "Home", // Menu / Start
  12: "Up",
  13: "Down",
  14: "Left",
  15: "Right",
};

// Directional inputs auto-repeat while held; everything else fires once per press.
const REPEATING = new Set(["Up", "Down", "Left", "Right", "VolumeDown", "VolumeUp"]);
const STICK_THRESHOLD = 0.6;
const REPEAT_DELAY_MS = 400;
const REPEAT_INTERVAL_MS = 120;

/**
 * Polls connected gamepads and calls onKey with a Roku key name.
 * Returns the connected controller's name (or null).
 * Note: browsers only expose a gamepad after a button press while the window is focused.
 */
export function useGamepad(onKey: (key: string) => void): string | null {
  const [name, setName] = useState<string | null>(null);
  const onKeyRef = useRef(onKey);
  onKeyRef.current = onKey;

  useEffect(() => {
    // key -> timestamp of next allowed fire; present while held.
    const held = new Map<string, number>();
    let raf = 0;
    let lastName: string | null = null;

    function tick(now: number) {
      const pads = Array.from(navigator.getGamepads()).filter(
        (p): p is Gamepad => p !== null && p.connected,
      );
      const pad = pads[0];
      const current = pad ? pad.id : null;
      if (current !== lastName) {
        lastName = current;
        setName(current);
      }

      const active = new Set<string>();
      if (pad) {
        for (const [idx, key] of Object.entries(BUTTON_MAP)) {
          const b = pad.buttons[Number(idx)];
          if (b && (b.pressed || b.value > 0.5)) active.add(key);
        }
        // Left stick doubles as a d-pad.
        const x = pad.axes[0] ?? 0;
        const y = pad.axes[1] ?? 0;
        if (x < -STICK_THRESHOLD) active.add("Left");
        if (x > STICK_THRESHOLD) active.add("Right");
        if (y < -STICK_THRESHOLD) active.add("Up");
        if (y > STICK_THRESHOLD) active.add("Down");
      }

      for (const key of active) {
        const next = held.get(key);
        if (next === undefined) {
          held.set(key, now + REPEAT_DELAY_MS);
          onKeyRef.current(key);
        } else if (REPEATING.has(key) && now >= next) {
          held.set(key, now + REPEAT_INTERVAL_MS);
          onKeyRef.current(key);
        }
      }
      for (const key of Array.from(held.keys())) {
        if (!active.has(key)) held.delete(key);
      }

      raf = requestAnimationFrame(tick);
    }

    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, []);

  return name;
}
