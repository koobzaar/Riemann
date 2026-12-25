import assert from "node:assert/strict";
import test from "node:test";
import type { DesignPoint, DesignRect } from "../lib/types.ts";
import {
  BADGE,
  badgeOver,
  besideCards,
  besideShop,
  inside,
  leastFit,
  PANEL_WIDTH,
  resized,
  shopArea,
  SIZES,
  type Stage,
  stageOf,
  wholeRoom,
  zoomOf,
} from "./layout.ts";

const FULL_HD = stageOf(1920, 1080);
const ZOOM = zoomOf(FULL_HD, 1);
/** The build at `at`, or where it starts, as wide as it is at 1920 × 1080. */
const build = (at: DesignPoint | null, height: number) => inside(at, PANEL_WIDTH * ZOOM, height, FULL_HD);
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

test("the text is as large in the window of any game, and only a small screen shrinks it", () => {
  const px = (width: number, height: number) => {
    const stage = stageOf(width, height);
    return Math.round(1000 * stage.scale * zoomOf(stage, 1));
  };
  assert.deepEqual([px(1920, 1080), px(2560, 1440), px(3440, 1440)], [850, 1000, 1000]);
  assert.deepEqual([px(3840, 2160), px(1280, 720)], [1500, 667]);
});

test("the corner that resizes stays under the pointer, between the two ends", () => {
  const [width, height] = [372, 700];
  const grown = (by: DesignPoint) => resized(1, by, width, height);
  assert.equal(grown({ x: width / 4, y: height / 4 }), 1.25);
  assert.equal(grown({ x: -width / 5, y: -height / 5 }), 0.8);
  assert.deepEqual([grown({ x: 9000, y: 9000 }), grown({ x: -9000, y: -9000 })], [SIZES.most, SIZES.least]);
});

test("the build starts clear of the game's own screen", () => {
  const own = rect(build(null, 700), PANEL_WIDTH * ZOOM, 700);
  for (const game of [ALLIES, SHOP]) assert.ok(apart(own, game), JSON.stringify([own, game]));
});

test("a block that would run off the stage moves back, and one taller than it keeps its tab", () => {
  assert.equal(build({ x: 72, y: 900 }, 800).y, 1080 - 800 - 12);
  assert.equal(build({ x: 72, y: 900 }, 4000).y, 12);
  assert.deepEqual(build({ x: 5000, y: 5000 }, 72), { x: 1920 - PANEL_WIDTH * ZOOM, y: 1080 - 72 - 12 });
  assert.deepEqual(build({ x: -40, y: -40 }, 72), { x: 0, y: 12 });
  assert.equal(build({ x: 72, y: 0 }, wholeRoom(FULL_HD)).y, 12);
});

test("the details stand beside the shop, clear of the map, the teams and the build", () => {
  const panel = build(null, 700);
  for (const [mode, games] of [["aram_mayhem", [MINIMAP, SHOP]], ["arena", [ARENA_CLOCK, ARENA_TEAMS, SHOP]]] as const) {
    const column = besideShop(panel, ZOOM, FULL_HD, mode);
    const own = rect(column, column.width, column.room);
    for (const game of games) assert.ok(apart(own, game), `${mode} ${JSON.stringify([own, game])}`);
  }
  const wide = stageOf(3440, 1440);
  const column = besideShop(panel, zoomOf(wide, 1), wide, "aram_mayhem");
  assert.equal(Math.round(column.x + column.width), Math.round(wide.width) - 16);
  assert.ok(column.x > shopArea(wide).right, "the shop stays in the middle of a wider screen");
});

test("a build dragged to the right leaves its place to the details", () => {
  const column = besideShop({ x: 1500, y: 64 }, ZOOM, FULL_HD, "aram_mayhem");
  assert.ok(column.x + column.width < 1500);
});

test("the columns beside the cards touch neither the cards nor what the game has around them", () => {
  const cases: [Stage, DesignRect[], "aram_mayhem" | "arena", DesignRect[]][] = [
    [FULL_HD, THREE, "aram_mayhem", [ALLIES, MINIMAP]],
    [FULL_HD, ARENA, "arena", [ARENA_CLOCK, ARENA_TEAMS]],
  ];
  for (const [stage, cards, mode, games] of cases) {
    for (const zoom of [SIZES.least * ZOOM, ZOOM, 1]) {
      const { left, right } = besideCards(cards, zoom, stage, mode);
      assert.ok(left, mode);
      for (const column of [left, right]) {
        if (column === null) continue;
        const own = rect(column, column.width, column.room);
        assert.ok(own.left >= 0 && own.right <= stage.width && own.bottom <= stage.height, JSON.stringify(own));
        for (const other of [...cards, ...games]) assert.ok(apart(own, other), `${mode} ${JSON.stringify([own, other])}`);
      }
    }
  }
  assert.deepEqual(besideCards(FOUR, ZOOM, FULL_HD, "aram_mayhem"), { left: null, right: null }, "four cards leave no room");
  assert.deepEqual(besideCards([], ZOOM, FULL_HD, null), { left: null, right: null });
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
