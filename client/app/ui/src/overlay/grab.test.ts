import assert from "node:assert/strict";
import test from "node:test";
import { grabbed } from "./grab.ts";

/** A block at the top left of the page, and what a drag did to it. */
function held() {
  const page = new EventTarget();
  const block = Object.assign(new EventTarget(), { setPointerCapture: () => {} });
  const heard: string[] = [];
  const grab = {
    slack: 12,
    scale: () => 2,
    start: () => heard.push("start"),
    move: (by: { x: number; y: number }) => heard.push(`${by.x},${by.y}`),
    drop: (keep: boolean) => heard.push(keep ? "drop" : "cut"),
  };
  const release = grabbed(grab, { page, hold: (on) => heard.push(on ? "hold" : "free") })(block as unknown as HTMLElement);
  /** Whether `type` got past the block, to what is under the pointer. */
  const at = (target: EventTarget, type: string, x = 0, buttons = 1) => {
    const event = Object.assign(new Event(type), { pointerId: 1, button: 0, buttons, clientX: x, clientY: 0 });
    target.dispatchEvent(event);
    return !event.cancelBubble;
  };
  return {
    heard,
    release,
    press: () => at(block, "pointerdown"),
    move: (x: number, buttons = 1) => at(page, "pointermove", x, buttons),
    up: (x: number) => at(page, "pointerup", x, 0),
    click: () => at(block, "click", 0, 0),
  };
}

test("a drag does not click what it began on, and a click may slide a little", () => {
  const { heard, press, move, up, click } = held();
  press();
  move(20);
  up(20);
  assert.ok(click(), "10 design px are a click");
  assert.deepEqual(heard.splice(0), ["hold", "free"]);

  press();
  move(30);
  up(40);
  assert.ok(!click());
  assert.deepEqual(heard, ["hold", "start", "15,0", "20,0", "free", "drop"]);
  assert.ok(click(), "the next one is a click again");
});

test("a release that the page never heard ends the drag at the next move", () => {
  const { heard, press, move } = held();
  press();
  move(40);
  move(60, 0);
  move(900, 0);
  assert.deepEqual(heard, ["hold", "start", "20,0", "30,0", "free", "drop"]);
});

test("a block that goes away in the middle of a drag gives the game its mouse back", () => {
  const { heard, press, move, release } = held();
  press();
  move(40);
  release();
  move(60);
  assert.deepEqual(heard, ["hold", "start", "20,0", "free", "cut"]);
});
