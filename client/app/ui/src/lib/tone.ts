import type { Tone } from "./types";

const COLORS: Record<Tone, string> = {
  up: "var(--teal)",
  down: "var(--down)",
  zero: "var(--zero)",
  tie: "var(--tear-text)",
  muted: "var(--muted)",
  plain: "var(--panel-text)",
  gold: "var(--gold)",
  bright: "var(--gold-hi)",
  silver: "var(--silver)",
};

export const toneColor = (tone: Tone) => COLORS[tone];
