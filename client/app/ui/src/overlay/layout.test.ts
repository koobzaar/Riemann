import assert from "node:assert/strict";
import test from "node:test";
import type { DesignPoint, DesignRect } from "../lib/types.ts";
import {
  BADGE,
  badgeOver,
  barUnder,
  besideCards,
  besideShop,
  DEFAULT_BAR,
  leastFit,
  PANEL_WIDTH,
  panelAt,
  panelRoom,
  shopArea,
  type Stage,
  stageOf,
  stripAt,
} from "./layout.ts";

const FULL_HD = stageOf(1920, 1080);
const rect = (at: DesignPoint, width: number, height: number): DesignRect => ({
  left: at.x,
  top: at.y,
  right: at.x + width,
  bottom: at.y + height,
});
const apart = (a: DesignRect, b: DesignRect) =>
  a.right <= b.left || b.right <= a.left || a.bottom <= b.top || b.bottom <= a.top;

/** What the game draws at 1920 × 1080, from crates/testdata/recorded/geometry.md. */
const MINIMAP = { left: 1642, top: 802, right: 1920, bottom: 1080 };
const ALLIES = { left: 4, top: 165, right: 66, bottom: 505 };
const SHOP = { left: 495, top: 168, right: 1287, bottom: 696 };
const ARENA_CLOCK = { left: 770, top: 0, right: 1148, bottom: 100 };
const ARENA_TEAMS = { left: 1670, top: 187, right: 1920, bottom: 850 };
const row = (lefts: number[], width: number, top: number, bottom: number): DesignRect[] =>
  lefts.map((left) => ({ left, top, right: left + width, bottom }));
const THREE = row([429, 798, 1167], 324, 192, 723);
const FOUR = row([246, 615, 984, 1353], 324, 192, 723);
const ARENA = row([445, 800, 1154], 320, 180, 708);

test("the stage is the one the core places the cards on", () => {
  const size = (width: number, height: number) => {
    const { width: w, height: h } = stageOf(width, height);
    return [Math.round(w), Math.round(h)];
  };
  // The same windows as a_client_of_any_shape_gets_a_stage_of_at_least_1920_by_1080 in Rust.
  assert.deepEqual(size(2560, 1440), [1920, 1080]);
  assert.deepEqual(size(3440, 1440), [2580, 1080]);
  assert.deepEqual(size(1024, 768), [1920, 1440]);
  assert.deepEqual(stageOf(0, 0), { width: 1920, height: 1080, scale: 1 }, "a window that is not laid out yet");
});

test("the strip and the panel it opens into keep clear of the game's own screen", () => {
  const strip = rect(stripAt(DEFAULT_BAR, 72, FULL_HD), PANEL_WIDTH, 72);
  const panel = rect(panelAt(DEFAULT_BAR, 700, FULL_HD), PANEL_WIDTH, 700);
  assert.deepEqual([strip.top, panel.top], [306, 64]);
  for (const own of [strip, panel]) {
    for (const game of [ALLIES, SHOP]) assert.ok(apart(own, game), JSON.stringify([own, game]));
  }
});

test("a panel that would run off the stage moves up, and one taller than it keeps its tab", () => {
  assert.equal(panelAt({ x: 72, y: 900 }, 800, FULL_HD).y, 1080 - 800 - 12);
  assert.equal(panelAt({ x: 72, y: 900 }, 4000, FULL_HD).y, 12);
  assert.deepEqual(stripAt({ x: 5000, y: 5000 }, 72, FULL_HD), { x: 1920 - PANEL_WIDTH, y: 1080 - 72 - 12 });
  assert.deepEqual(stripAt({ x: -40, y: -40 }, 72, FULL_HD), { x: 0, y: 12 });
  assert.ok(panelRoom(FULL_HD) < 1080);
});

test("a panel dropped somewhere closes into the strip it will open from again", () => {
  const dropped = { x: 600, y: 200 };
  assert.deepEqual(panelAt(barUnder(dropped), 500, FULL_HD), dropped);
});

test("the reasons stand beside the shop, clear of the map, the teams and the panel", () => {
  const panel = panelAt(DEFAULT_BAR, 700, FULL_HD);
  for (const [mode, games] of [["aram_mayhem", [MINIMAP, SHOP]], ["arena", [ARENA_CLOCK, ARENA_TEAMS, SHOP]]] as const) {
    const column = besideShop(panel, FULL_HD, mode);
    const own = rect(column, column.width, column.room);
    for (const game of games) assert.ok(apart(own, game), `${mode} ${JSON.stringify([own, game])}`);
  }
  const wide = stageOf(3440, 1440);
  const column = besideShop(panel, wide, "aram_mayhem");
  assert.equal(Math.round(column.x + column.width), Math.round(wide.width) - 16);
  assert.ok(column.x > shopArea(wide).right, "the shop stays in the middle of a wider screen");
});

test("a panel dragged to the right leaves its place to the reasons", () => {
  const column = besideShop({ x: 1500, y: 64 }, FULL_HD, "aram_mayhem");
  assert.ok(column.x + column.width < 1500);
});

test("the columns beside the cards touch neither the cards nor what the game has around them", () => {
  const cases: [Stage, DesignRect[], "aram_mayhem" | "arena", DesignRect[]][] = [
    [FULL_HD, THREE, "aram_mayhem", [ALLIES, MINIMAP]],
    [FULL_HD, ARENA, "arena", [ARENA_CLOCK, ARENA_TEAMS]],
  ];
  for (const [stage, cards, mode, games] of cases) {
    const { left, right } = besideCards(cards, stage, mode);
    assert.ok(left, mode);
    for (const column of [left, right]) {
      if (column === null) continue;
      const own = rect(column, column.width, column.room);
      assert.ok(own.left >= 0 && own.right <= stage.width && own.bottom <= stage.height, JSON.stringify(own));
      for (const other of [...cards, ...games]) assert.ok(apart(own, other), `${mode} ${JSON.stringify([own, other])}`);
    }
  }
  assert.deepEqual(besideCards(FOUR, FULL_HD, "aram_mayhem"), { left: null, right: null }, "four cards leave no room");
  assert.deepEqual(besideCards([], FULL_HD, null), { left: null, right: null });
});

test("the badges of a row are level at the top and leave the Arena's countdown in sight", () => {
  for (const [cards, height] of [[THREE, BADGE.plain], [FOUR, BADGE.detailed], [ARENA, BADGE.arena]] as const) {
    const tops = cards.map((card, index) => badgeOver(card, index === 1, height).top);
    assert.equal(new Set(tops).size, 1, JSON.stringify(tops));
  }
  for (const card of ARENA) assert.ok(apart(badgeOver(card, true, BADGE.arena), ARENA_CLOCK));
});

test("a column gives up no more than it must, and all it can when nothing is enough", () => {
  const heights = [900, 800, 700, 500];
  const at = (room: number) => leastFit(3, (level) => heights[level] ?? 0, room);
  assert.deepEqual([at(1000), at(800), at(750), at(100)], [0, 1, 2, 3]);
});
