import assert from "node:assert/strict";
import { test } from "node:test";
import { justFilled } from "./ring";

test("only gold that arrives for the item already up is celebrated", () => {
  const short = { item: "infinity_edge", ring: 99 };
  const paid = { item: "infinity_edge", ring: 100 };
  assert.ok(justFilled(short, paid));
  assert.ok(!justFilled(paid, paid), "once");
  assert.ok(!justFilled(null, paid), "the panel opened on it");
  assert.ok(!justFilled({ item: "the_collector", ring: 40 }, paid), "another item took the lead");
  assert.ok(!justFilled({ item: "infinity_edge", ring: null }, paid), "it had no price until now");
});
