import assert from "node:assert/strict";
import test from "node:test";
import { blockBrowserDialogs } from "./browser.ts";

test("the overlay blocks the browser menu and Print without blocking panel clicks or ordinary keys", () => {
  const target = new EventTarget();
  blockBrowserDialogs(target);
  const allowed = (type: string, key = "", ctrlKey = false) =>
    target.dispatchEvent(Object.assign(new Event(type, { cancelable: true }), { key, ctrlKey }));

  assert.equal(allowed("contextmenu"), false);
  assert.equal(allowed("keydown", "p", true), false);
  assert.equal(allowed("keydown", "P", true), false);
  assert.equal(allowed("keydown", "p"), true);
  assert.equal(allowed("keydown", "a", true), true);
  assert.equal(allowed("click"), true);
});
