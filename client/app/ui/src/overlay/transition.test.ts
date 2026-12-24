import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import type { View } from "../lib/types.ts";
import { opensOrCloses } from "./transition.ts";

const views = JSON.parse(
  readFileSync(new URL("./fixtures/situations/en_us.json", import.meta.url), "utf8"),
) as Record<string, View>;

test("only the strip opening into the panel, and back, moves", () => {
  const moves = (from: string, to: string) => opensOrCloses(views[from]!, views[to]!);
  assert.ok(moves("fight_saving", "dead") && moves("dead", "fight_saving"));
  assert.ok(moves("arena_fight", "arena_ready"));
  // A new number, a card offer, or nothing at all is only drawn.
  assert.ok(!moves("dead", "dead_ready") && !moves("fight_saving", "fight_ready"));
  assert.ok(!moves("fight_saving", "cards") && !moves("cards", "dead"));
  assert.ok(!opensOrCloses({ ...views.dead!, panel: null }, views.dead!));
});
