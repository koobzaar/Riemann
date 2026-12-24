// The measuring behind regions.svelte.ts, apart from the page and Svelte: what Rust is told
// follows the pieces wherever they are drawn, once per frame and never during a drag.

import type { DesignRect } from "../lib/types";

/** Rust refuses more (`MAX_REGIONS` in src-tauri/src/runtime/mod.rs). */
export const MAX_REGIONS = 64;

export interface Measured<I> {
  rect: DesignRect;
  info: I;
}

/** Where the pieces are and where their regions go. */
export interface Surface<E, I> {
  /** The piece's box in design px; `null` when it is not drawn. */
  rect(element: E, scale: number): DesignRect | null;
  frame(run: () => void): number;
  cancel(frame: number): void;
  report(clicks: DesignRect[], hovers: DesignRect[]): Promise<unknown>;
  /** The hover regions changed. */
  hovers(next: Measured<I>[]): void;
}

const area = ({ left, top, right, bottom }: DesignRect) => (right - left) * (bottom - top);

const sameRect = (a: DesignRect, b: DesignRect) =>
  a.left === b.left && a.top === b.top && a.right === b.right && a.bottom === b.bottom;

export class Measurer<E, I> {
  private readonly surface: Surface<E, I>;
  private readonly clicks = new Set<E>();
  private readonly hovers = new Map<E, I>();
  private scale = 1;
  private frame = 0;
  private paused = false;
  private reported = "";
  private last: Measured<I>[] = [];

  constructor(surface: Surface<E, I>) {
    this.surface = surface;
  }

  setScale(value: number) {
    this.scale = value;
    this.remeasure();
  }

  /** While the panel is dragged Rust holds the mouse anyway: nothing is measured until the drop. */
  setPaused(value: boolean) {
    this.paused = value;
    if (value) this.stop();
    else this.remeasure();
  }

  remeasure() {
    if (this.frame === 0 && !this.paused) this.frame = this.surface.frame(() => this.measure());
  }

  stop() {
    this.surface.cancel(this.frame);
    this.frame = 0;
  }

  /** Takes the mouse over `element` until the returned function lets it go. */
  click(element: E): () => void {
    this.clicks.add(element);
    this.remeasure();
    return () => {
      this.clicks.delete(element);
      this.remeasure();
    };
  }

  /** Reports the cursor over `element`, which opens `info`, until the returned function stops it. */
  hover(element: E, info: I): () => void {
    this.hovers.set(element, info);
    this.remeasure();
    return () => {
      this.hovers.delete(element);
      this.remeasure();
    };
  }

  private measure() {
    this.frame = 0;
    const rect = (element: E) => this.surface.rect(element, this.scale);
    const clickRects = [...this.clicks].flatMap((element) => rect(element) ?? []).slice(0, MAX_REGIONS);
    const next = [...this.hovers]
      .flatMap(([element, info]) => {
        const box = rect(element);
        return box === null ? [] : [{ rect: box, info }];
      })
      // Where two overlap the smaller one is meant: Rust and the page take the first that holds
      // the cursor.
      .sort((a, b) => area(a.rect) - area(b.rect))
      .slice(0, MAX_REGIONS);
    const same =
      this.last.length === next.length &&
      this.last.every((m, i) => {
        const other = next[i];
        return other !== undefined && m.info === other.info && sameRect(m.rect, other.rect);
      });
    if (!same) {
      this.last = next;
      this.surface.hovers(next);
    }
    const hoverRects = next.map(({ rect: box }) => box);
    const key = JSON.stringify([clickRects, hoverRects]);
    if (key === this.reported) return;
    this.reported = key;
    this.surface.report(clickRects, hoverRects).catch((error: unknown) => {
      this.reported = "";
      console.error("regions", error);
    });
  }
}
