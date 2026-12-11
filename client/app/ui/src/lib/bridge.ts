// Every call into Rust and every event from it goes through here.

import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import type { Controls, DesignPoint, DesignRect, Info, Ocr, Snapshot, UiCommand, View } from "./types";

export type Strings = Record<string, string>;
export type Cursor = DesignPoint | null;

/** The events Rust emits (src-tauri/src/shell/bridge.rs and overlay.rs) and their payloads. */
export interface Events {
  view: View;
  controls: Controls;
  info: Info;
  ocr: Ocr;
  cursor: Cursor;
}

export const snapshot = () => invoke<Snapshot>("snapshot");
export const strings = () => invoke<Strings>("strings");

/** Resolves to the locale key of the refusal, or null when Rust took the command. */
export async function send(command: UiCommand): Promise<string | null> {
  try {
    await invoke("send", { command });
    return null;
  } catch (error) {
    if (typeof error === "string") return error;
    console.error("send", error);
    return "error.stopped";
  }
}

export const regions = (clicks: DesignRect[], hovers: DesignRect[]) => invoke("regions", { clicks, hovers });
export const drag = (active: boolean) => invoke("drag", { active });
/** The overlay page runs: Rust keeps its window a pixel wide until then. */
export const ready = () => invoke("overlay_ready");

/** Events are emitted to one window, so only that window's listeners hear them. */
export function on<K extends keyof Events>(event: K, handler: (payload: Events[K]) => void): Promise<() => void> {
  return getCurrentWebviewWindow().listen<Events[K]>(event, ({ payload }) => handler(payload));
}

/** `{name}` placeholders filled from `values`; an unknown key shows as itself. */
export function t(table: Strings, key: string, values: Record<string, string> = {}): string {
  const text = Object.hasOwn(table, key) ? (table[key] ?? key) : key;
  return text.replace(/\{(\w+)\}/g, (whole, name: string) => (Object.hasOwn(values, name) ? values[name] : whole) ?? whole);
}
