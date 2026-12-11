// The overlay's geometry, in design px (the stage is 1920 wide, scaled to the game's client).

import type { DesignPoint, DesignRect, WhySection } from "../lib/types";

export const DESIGN_WIDTH = 1920;
export const PANEL_WIDTH = 342;
/** Room kept under the bar so a tall panel stays on screen; a taller one keeps its own height. */
export const PANEL_ROOM = 411;
export const BAR_HEIGHT = 24;
export const DEFAULT_BAR: DesignPoint = { x: 72, y: 306 };

export interface Stage {
  width: number;
  height: number;
}

/** The Build bar's spot, kept on a stage of `height` with the panel's `body` (its rendered
 *  height under the bar) inside; a stage shorter than the panel pins it to the top. */
export function clampBar(at: DesignPoint, height: number, body = 0): DesignPoint {
  const room = Math.max(PANEL_ROOM, body);
  return {
    x: Math.min(Math.max(at.x, 0), DESIGN_WIDTH - PANEL_WIDTH),
    y: Math.min(Math.max(at.y, BAR_HEIGHT), Math.max(BAR_HEIGHT, height - room)),
  };
}

/** Keep the build controls outside the offer, without overwriting the saved position. */
export function besideOffer(at: DesignPoint, cards: readonly DesignRect[], minimized: boolean): DesignPoint {
  if (!cards.length) return at;
  const left = Math.min(...cards.map(c => c.left));
  const right = Math.max(...cards.map(c => c.right));
  const top = Math.min(...cards.map(c => c.top));
  const x = at.x >= right ? at.x : Math.min(at.x, Math.max(0, left - PANEL_WIDTH - 10));
  return { x, y: minimized ? Math.max(34, top - 16) : at.y };
}

export const LEDGER = { width: 400, pad: 14, title: 34, head: 24, line: 20, margin: 8 } as const;

export interface FittedLedger {
  sections: WhySection[];
  hidden: number;
  height: number;
}

/** The ledger's lines that fit the stage: the last sections (context, then confidence) give way
 *  first, and the "+N more lines" row they leave takes a line's room too. */
export function fitLedger(all: readonly WhySection[], stageHeight: number): FittedLedger {
  const sections = all.map((section) => ({ ...section, lines: [...section.lines] }));
  const room = stageHeight - 2 * LEDGER.margin;
  let height =
    2 * LEDGER.pad + LEDGER.title + sections.reduce((sum, s) => sum + LEDGER.head + LEDGER.line * s.lines.length, 0);
  let hidden = 0;
  for (const section of [...sections].reverse()) {
    while (section.lines.length > 0 && height + (hidden > 0 ? LEDGER.line : 0) > room) {
      section.lines.pop();
      height -= LEDGER.line;
      hidden += 1;
    }
  }
  return { sections, hidden, height: height + (hidden > 0 ? LEDGER.line : 0) };
}

/** Beside the panel (right, else left), level with the hovered piece, inside the stage. */
export function placeLedger(panel: DesignRect, piece: DesignRect, height: number, stage: Stage): DesignPoint {
  const beside = panel.right + 12;
  const x = beside + LEDGER.width > stage.width - LEDGER.margin ? panel.left - 12 - LEDGER.width : beside;
  const top = Math.min(Math.max(LEDGER.margin, piece.top - 20), stage.height - height - LEDGER.margin);
  return { x: Math.max(LEDGER.margin, x), y: Math.max(0, top) };
}
