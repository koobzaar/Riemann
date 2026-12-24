// The overlay is click-through: Rust takes the mouse only over the rectangles reported here
// ("clicks"), and reports the cursor only over the others ("hovers"), in design px. The
// measuring itself is in measure.ts.

import { regions } from "../lib/bridge";
import { Measurer, type Measured } from "./measure";

/** Raw: the list is only ever replaced, never changed in place. */
class Measurements {
  hovers = $state.raw<Measured<string>[]>([]);
}

export const measured = new Measurements();

const measurer = new Measurer<HTMLElement, string>({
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
export const clickable = (element: HTMLElement) => measurer.click(element);
/** `key`: what focus.ts makes of the cursor being there. */
export const hoverable = (key: string) => (element: HTMLElement) => measurer.hover(element, key);
