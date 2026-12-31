import type { Problem, Settings } from "./app";

/** Keep in sync with `PhonePlatform` in `src-tauri/src/devices/platform.rs`. */
export type PhonePlatform = "ios" | "android";

/** Keep in sync with `Phone` in `src-tauri/src/devices/mod.rs`. */
export interface Phone {
  platform: PhonePlatform;
  address: string;
}

/** Keep in sync with `QrCode` in `src-tauri/src/devices/qr.rs`. */
export interface QrCode {
  /** Squares along each side. */
  size: number;
  /** Row by row: "1" is dark and "0" is light. */
  squares: string;
}

/** Keep in sync with `Stats` in `src-tauri/src/state.rs`. */
export interface Stats {
  width: number;
  height: number;
  framesPerSecond: number;
  kilobitsPerSecond: number;
  roundTripMs: number | null;
  hardwareEncoder: boolean;
}

/** Keep in sync with `Connection` in `src-tauri/src/state.rs`. */
export type Connection =
  | { state: "idle" }
  | { state: "pairing"; url: string; qr: QrCode }
  | { state: "approval"; phone: Phone }
  | { state: "connecting"; phone: Phone }
  | { state: "connected"; phone: Phone; stats: Stats | null };

/** Keep in sync with `Update` in `src-tauri/src/state.rs`. */
export interface Update {
  connection: Connection;
  /** Why the last connection ended, if there is something to say. */
  problem: Problem | null;
  settings: Settings;
}
