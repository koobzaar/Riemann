// Dragging a block of the overlay by any point of it, or by its corner. While a press lasts Rust
// keeps the mouse for the page, wherever the cursor goes.

import { drag } from "../lib/bridge";
import type { DesignPoint } from "../lib/types";

export interface Grab {
  /** Design px a press travels before it drags: a quick click slides a little. */
  slack: number;
  /** Window px in a design px. */
  scale(): number;
  start(): void;
  /** The pointer is `by` design px from where the press began. */
  move(by: DesignPoint): void;
  /** Let go after a drag; `keep` is false when something cut it short. */
  drop(keep: boolean): void;
}

/** Where the pointer is heard while a press lasts, and who keeps the mouse meanwhile. */
export interface Host {
  page: EventTarget;
  hold(on: boolean): void;
}

const hold = (on: boolean) => {
  drag(on).catch((error: unknown) => console.error("drag", error));
};

export const grabbed = (grab: Grab, host?: Host) => (block: HTMLElement) => {
  const { page, hold: keep } = host ?? { page: window, hold };
  let press: { id: number; x: number; y: number; dragged: boolean; heard: AbortController } | null = null;
  /** The click that ends a drag is not one for the button it began on. */
  let swallow = false;

  function down(event: PointerEvent) {
    if (event.button !== 0 || press !== null) return;
    // The corner is inside a block that moves.
    event.stopPropagation();
    swallow = false;
    const heard = new AbortController();
    press = { id: event.pointerId, x: event.clientX, y: event.clientY, dragged: false, heard };
    for (const [type, listen] of [["pointermove", move], ["pointerup", up], ["pointercancel", cut]] as const) {
      page.addEventListener(type, (heardEvent) => listen(heardEvent as PointerEvent), { signal: heard.signal });
    }
    keep(true);
  }

  function follow(event: PointerEvent) {
    if (press === null) return;
    const scale = grab.scale();
    const by = { x: (event.clientX - press.x) / scale, y: (event.clientY - press.y) / scale };
    if (!press.dragged) {
      if (Math.max(Math.abs(by.x), Math.abs(by.y)) < grab.slack) return;
      press.dragged = true;
      swallow = true;
      // Not before: a captured press would never reach the button under it.
      block.setPointerCapture(press.id);
      grab.start();
    }
    grab.move(by);
  }

  function end(commit: boolean) {
    if (press === null) return;
    const { dragged, heard } = press;
    press = null;
    heard.abort();
    keep(false);
    if (dragged) grab.drop(commit);
  }

  const ours = (event: PointerEvent) => press !== null && event.pointerId === press.id;

  function move(event: PointerEvent) {
    if (!ours(event)) return;
    follow(event);
    // A release outside the window may never reach the page: the next move shows it.
    if ((event.buttons & 1) === 0) end(true);
  }
  function up(event: PointerEvent) {
    if (!ours(event)) return;
    follow(event);
    end(true);
  }
  function cut(event: PointerEvent) {
    if (ours(event)) end(false);
  }
  function lost(event: PointerEvent) {
    if (ours(event)) end((event.buttons & 1) === 0);
  }
  function click(event: MouseEvent) {
    if (swallow) event.stopPropagation();
    swallow = false;
  }

  block.addEventListener("pointerdown", down);
  block.addEventListener("lostpointercapture", lost);
  block.addEventListener("click", click, { capture: true });
  return () => {
    block.removeEventListener("pointerdown", down);
    block.removeEventListener("lostpointercapture", lost);
    block.removeEventListener("click", click, { capture: true });
    // Gone in the middle of a drag, as when the panel folds: the game gets its mouse back.
    end(false);
  };
};
