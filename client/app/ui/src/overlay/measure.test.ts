import assert from "node:assert/strict";
import test from "node:test";
import type { DesignRect } from "../lib/types.ts";
import { Measurer, type Measured } from "./measure.ts";

/** A piece drawn at `box`, moved by changing it, as the Build bar's drag moves the panel. */
interface Piece {
  box: DesignRect;
}

function surface() {
  const frames = new Map<number, () => void>();
  let next = 0;
  const reports: { clicks: DesignRect[]; hovers: DesignRect[] }[] = [];
  let hovers: Measured<string>[] = [];
  const measurer = new Measurer<Piece, string>({
    rect: (piece, scale) => ({
      left: piece.box.left / scale,
      top: piece.box.top / scale,
      right: piece.box.right / scale,
      bottom: piece.box.bottom / scale,
    }),
    frame: (run) => {
      frames.set(++next, run);
      return next;
    },
    cancel: (frame) => frames.delete(frame),
    report: (clicks, hoverRects) => {
      reports.push({ clicks, hovers: hoverRects });
      return Promise.resolve();
    },
    hovers: (next) => (hovers = next),
  });
  const draw = () => {
    const due = [...frames.values()];
    frames.clear();
    for (const run of due) run();
  };
  return { measurer, frames, reports, draw, hovers: () => hovers };
}

const at = (left: number, top: number): DesignRect => ({ left, top, right: left + 100, bottom: top + 20 });

test("a dragged panel reports its pieces where they were dropped, not where they were", () => {
  const { measurer, frames, reports, draw, hovers } = surface();
  const bar = { box: at(72, 282) };
  const defense = { box: at(88, 600) };
  measurer.click(bar);
  measurer.hover(defense, "defense");
  draw();
  assert.deepEqual(reports.at(-1), { clicks: [at(72, 282)], hovers: [at(88, 600)] });

  measurer.remeasure();
  measurer.setPaused(true);
  bar.box = at(272, 382);
  defense.box = at(288, 700);
  measurer.remeasure();
  draw();
  assert.deepEqual(reports.at(-1), { clicks: [at(72, 282)], hovers: [at(88, 600)] }, "nothing is measured during the drag");
  measurer.setPaused(false);
  draw();
  assert.deepEqual(reports.at(-1), { clicks: [at(272, 382)], hovers: [at(288, 700)] });
  assert.deepEqual(
    hovers().map(({ rect, info }) => [rect, info]),
    [[at(288, 700), "defense"]],
    "the ledger opens over the new spot only",
  );

  const count = reports.length;
  measurer.remeasure();
  draw();
  assert.equal(reports.length, count, "an unchanged layout is not sent again");
});

test("a piece gone is no longer reported", () => {
  const { measurer, reports, draw } = surface();
  const release = measurer.hover({ box: at(0, 0) }, "hero");
  draw();
  release();
  draw();
  assert.deepEqual(reports.at(-1), { clicks: [], hovers: [] });
});

test("where two pieces overlap the smaller one is under the cursor", () => {
  const { measurer, reports, draw, hovers } = surface();
  const shop = { box: { left: 0, top: 0, right: 800, bottom: 500 } };
  const row = { box: at(100, 100) };
  measurer.hover(shop, "shop");
  measurer.hover(row, "row");
  draw();
  // Rust and the page both take the first region that holds the cursor.
  assert.deepEqual(reports.at(-1)?.hovers, [row.box, shop.box]);
  assert.deepEqual(hovers().map(({ info }) => info), ["row", "shop"]);
});
