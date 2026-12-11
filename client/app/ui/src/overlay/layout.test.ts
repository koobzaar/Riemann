import assert from "node:assert/strict";
import test from "node:test";
import type { WhyLine, WhySection } from "../lib/types.ts";
import {
  BAR_HEIGHT,
  besideOffer,
  clampBar,
  DEFAULT_BAR,
  fitLedger,
  LEDGER,
  PANEL_ROOM,
  PANEL_WIDTH,
  placeLedger,
} from "./layout.ts";

const line = (text: string): WhyLine => ({ text, value: "", tone: "plain", icon_url: null, letter: "", code: "" });
const section = (title: string, count: number): WhySection => ({
  title,
  total: "",
  lines: Array.from({ length: count }, (_, n) => line(`${title} ${n}`)),
});

test("a ledger that fits keeps every line", () => {
  const fitted = fitLedger([section("stats", 3), section("context", 2)], 1080);
  assert.equal(fitted.hidden, 0);
  assert.equal(fitted.height, 2 * LEDGER.pad + LEDGER.title + 2 * LEDGER.head + 5 * LEDGER.line);
});

test("a short stage drops the context first and counts the more-lines row", () => {
  const full = 2 * LEDGER.pad + LEDGER.title + 2 * LEDGER.head + 3 * LEDGER.line;
  // One line over: dropping one adds the "+1 more lines" row, so a second must go.
  const fitted = fitLedger([section("stats", 1), section("context", 2)], full - 1 + 2 * LEDGER.margin);
  assert.equal(fitted.hidden, 2);
  assert.deepEqual(
    fitted.sections.map((s) => s.lines.length),
    [1, 0],
  );
  assert.ok(fitted.height <= full - 1);
});

test("a stage shorter than the ledger hides every line but never goes negative", () => {
  const fitted = fitLedger([section("stats", 4)], 10);
  assert.equal(fitted.hidden, 4);
  assert.equal(fitted.sections[0]?.lines.length, 0);
});

test("the Build bar stays on stage, even on a stage shorter than the panel", () => {
  assert.deepEqual(clampBar({ x: -50, y: 9999 }, 1080), { x: 0, y: 1080 - 411 });
  assert.deepEqual(clampBar({ x: 5000, y: -3 }, 0), { x: 1920 - 342, y: 24 });
  // Three builds and the split boots footer are taller than the room kept.
  assert.deepEqual(clampBar({ x: 72, y: 669 }, 1080, 520), { x: 72, y: 1080 - 520 });
  assert.deepEqual(clampBar({ x: 72, y: 669 }, 1080, 200), { x: 72, y: 669 }, "a short panel keeps the room");
});

test("the ledger goes left of a panel at the right edge and stays inside a short stage", () => {
  const panel = { left: 1578, top: 300, right: 1920, bottom: 711 };
  const piece = { left: 1600, top: 500, right: 1640, bottom: 540 };
  const at = placeLedger(panel, piece, 500, { width: 1920, height: 100 });
  assert.deepEqual(at, { x: 1578 - 12 - 400, y: 0 });
  assert.deepEqual(placeLedger({ ...panel, left: 72, right: 414 }, piece, 100, { width: 1920, height: 1080 }), {
    x: 426,
    y: 480,
  });
});

test("the default panel clears the HUD", () => {
  // crates/testdata/recorded/geometry.md, in 640×360 reference pixels: ×3 is the 1920 stage.
  const hud: [string, number, number, number, number][] = [
    ["Mayhem ally portraits", 0, 54, 22, 167],
    ["Mayhem open shop", 165, 56, 429, 232],
    ["Mayhem lower central HUD", 184, 295, 405, 360],
    ["Mayhem minimap", 546, 264, 640, 360],
  ];
  // The bar sits above its anchor.
  const panel = {
    left: DEFAULT_BAR.x,
    top: DEFAULT_BAR.y - BAR_HEIGHT,
    right: DEFAULT_BAR.x + PANEL_WIDTH,
    bottom: DEFAULT_BAR.y + PANEL_ROOM,
  };
  for (const [name, left, top, right, bottom] of hud) {
    const apart =
      panel.right <= left * 3 || right * 3 <= panel.left || panel.bottom <= top * 3 || bottom * 3 <= panel.top;
    assert.ok(apart, name);
  }
});

test("a saved bar clears the left focus panel and the game cards during an offer", () => {
  const cards = [{ left: 429, right: 753, top: 192, bottom: 723 }];
  const saved = { x: 560, y: 306 };
  const at = besideOffer(saved, cards, true);
  assert.ok(at.x + PANEL_WIDTH < cards[0]!.left && at.y < cards[0]!.top);
  assert.deepEqual(besideOffer(saved, [], true), saved);
});
