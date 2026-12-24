// The overlay's geometry, in design px. What the game itself draws where is measured in
// crates/testdata/recorded/geometry.md.

import type { DesignPoint, DesignRect, GameMode } from "../lib/types";

export interface Stage {
  width: number;
  height: number;
  /** Window px in a design px. */
  scale: number;
}

/** The window scaled to hold 1920×1080, whatever its shape: `design_scale` in
 *  crates/core/src/view/mod.rs, which places the cards, is the same rule. */
export function stageOf(width: number, height: number): Stage {
  const scale = Math.min(width / 1920, height / 1080);
  return scale > 0 ? { width: width / scale, height: height / scale, scale } : { width: 1920, height: 1080, scale: 1 };
}

export const PANEL_WIDTH = 372;
/** The top left corner of the strip of the fight, which is what the player drags and Rust saves. */
export const DEFAULT_BAR: DesignPoint = { x: 72, y: 306 };
/** How far above the strip the panel it opens into starts: there is more of it to show. */
const RISE = 242;
/** Kept free at the edges of the stage. */
const MARGIN = 12;
/** The side of the game's minimap, in the bottom right corner. The Arena has none. */
const MINIMAP = 278;
/** The Arena's list of teams, at the right edge. */
const TEAMS = 250;
/** Between the overlay and what it stands beside. */
const GAP = 20;

/** Where a box of `height` wanted `at` a point goes to stay on the stage; one taller than the
 *  stage keeps its top. */
function inside(at: DesignPoint, height: number, stage: Stage): DesignPoint {
  return {
    x: Math.max(0, Math.min(at.x, stage.width - PANEL_WIDTH)),
    y: Math.max(MARGIN, Math.min(at.y, stage.height - height - MARGIN)),
  };
}

export const stripAt = (bar: DesignPoint, height: number, stage: Stage) => inside(bar, height, stage);
export const panelAt = (bar: DesignPoint, height: number, stage: Stage) =>
  inside({ x: bar.x, y: bar.y - RISE }, height, stage);
/** The strip's place for a panel dragged `to` a point. */
export const barUnder = (to: DesignPoint): DesignPoint => ({ x: to.x, y: to.y + RISE });
/** The most a panel can take of the stage. */
export const panelRoom = (stage: Stage) => stage.height - 2 * MARGIN;

/** A column of cards, and the height it can take. */
export interface Column {
  x: number;
  y: number;
  width: number;
  room: number;
}

/** From `y` down to what the game has at the right. */
const roomRight = (y: number, stage: Stage, arena: boolean) => stage.height - (arena ? 0 : MINIMAP) - MARGIN - y;

/** Beside the shop; at the left when the panel was dragged over there. */
export function besideShop(panel: DesignPoint, stage: Stage, mode: GameMode | null): Column {
  const arena = mode === "arena";
  const width = arena ? 360 : 420;
  const y = 72;
  const x = stage.width - width - (arena ? TEAMS + 16 : 16);
  const taken = panel.x + PANEL_WIDTH + MARGIN > x;
  return { x: taken ? DEFAULT_BAR.x : x, y, width, room: roomRight(y, stage, arena) };
}

/** Narrower than this a side of the cards has no room for anything. */
const LEAST = 300;

/** The columns at the two sides of the cards on offer; `null` where there is no room. */
export function besideCards(
  cards: readonly DesignRect[],
  stage: Stage,
  mode: GameMode | null,
): { left: Column | null; right: Column | null } {
  if (cards.length === 0) return { left: null, right: null };
  const left = Math.min(...cards.map((card) => card.left)) - GAP;
  const right = Math.max(...cards.map((card) => card.right)) + GAP;
  const y = Math.min(...cards.map((card) => card.top));
  const arena = mode === "arena";
  const leftWidth = Math.min(arena ? 372 : 340, left - 52);
  const rightWidth = Math.min(392, stage.width - (arena ? TEAMS : 0) - 16 - right);
  return {
    left: leftWidth < LEAST ? null : { x: left - leftWidth, y, width: leftWidth, room: stage.height - y - MARGIN },
    right: rightWidth < LEAST ? null : { x: right, y, width: rightWidth, room: roomRight(y, stage, arena) },
  };
}

/** How high the badges of an offer are. The Arena's countdown ends 80 px above its cards. */
export const BADGE = { plain: 76, detailed: 82, arena: 62 };

/** The badge over a card. The best one is wider, its white frame going on around the card. */
export function badgeOver(card: DesignRect, best: boolean, height: number): DesignRect {
  const [side, gap, extra] = best ? [5, 4, 8] : [0, 12, 0];
  const bottom = card.top - gap;
  return { left: card.left - side, right: card.right + side, top: bottom - height - extra, bottom };
}

/** Where the game's shop opens: while the mouse is there its descriptions need the room. */
export function shopArea(stage: Stage): DesignRect {
  const shift = (stage.width - 1920) / 2;
  return { left: 490 + shift, top: 165, right: 1290 + shift, bottom: 700 };
}

export const contains = (rect: DesignRect, at: DesignPoint) =>
  at.x >= rect.left && at.x <= rect.right && at.y >= rect.top && at.y <= rect.bottom;

/** The first of `levels` that fits, each hiding more than the one before; the last when none does. */
export function leastFit(levels: number, height: (level: number) => number, room: number): number {
  let level = 0;
  while (level < levels && height(level) > room) level += 1;
  return level;
}
