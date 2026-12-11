// The overlay is click-through: Rust takes the mouse only over the rectangles reported here
// ("clicks"), and reports the cursor only over the others ("hovers"), in design px. The
// measuring itself is in measure.ts.

import { regions } from "../lib/bridge";
import type { DesignPoint, DesignRect, Titled } from "../lib/types";
import { Measurer, type Measured as MeasuredOf } from "./measure";

export interface HoverInfo {
  titled: Titled;
  icon: string | null;
  letter: string;
}

export type Measured = MeasuredOf<HoverInfo | "card">;

/** Raw: the list is only ever replaced, never changed in place. */
class Measurements {
  hovers = $state.raw<Measured[]>([]);
}

export const measured = new Measurements();

const measurer = new Measurer<HTMLElement, HoverInfo | "card">({
  rect(element, scale) {
    const box = element.getBoundingClientRect();
    if (box.width === 0 || box.height === 0 || !(scale > 0)) return null;
    return { left: box.left / scale, top: box.top / scale, right: box.right / scale, bottom: box.bottom / scale };
  },
  frame: (run) => requestAnimationFrame(run),
  cancel: (frame) => cancelAnimationFrame(frame),
  report: (clicks, hovers) => regions(clicks, hovers),
  hovers(next) {
    measured.hovers = next;
  },
});

export const setScale = (value: number) => measurer.setScale(value);
export const setPaused = (value: boolean) => measurer.setPaused(value);
export const remeasure = () => measurer.remeasure();
export const stopMeasuring = () => measurer.stop();
export const cardHover = (element: HTMLElement) => measurer.hover(element, "card");
export const clickable = (element: HTMLElement) => measurer.click(element);
export const hoverable = (info: HoverInfo | null) => (element: HTMLElement) =>
  info === null ? undefined : measurer.hover(element, info);

export const contains = (rect: DesignRect, at: DesignPoint) =>
  at.x >= rect.left && at.x <= rect.right && at.y >= rect.top && at.y <= rect.bottom;
