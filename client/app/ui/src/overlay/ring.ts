// The ring around a piece: what the player holds of its price, in components and gold.

/** The room between a piece of `side` and its ring, and the ring's stroke, in design px. */
export const ringOf = (side: number) => (side >= 70 ? { gap: 6, stroke: 3.5 } : { gap: 5, stroke: 2.5 });

export type Holding = { item: string | null; ring: number | null };

/** Whether the gold for the same item was short a moment ago and is there now. An item that
 *  arrives already paid for, or a panel that opens on one, is no news. */
export const justFilled = (before: Holding | null, now: Holding) =>
  before !== null && before.item === now.item && before.ring !== null && before.ring < 100 && (now.ring ?? 0) >= 100;

const EDGE = 1.5;

/** A rounded square inside a box, or a circle when `radius` is half of it, drawn from the middle
 *  of the top and clockwise, so that a dash along it fills as the hand of a clock turns. */
export function outline(box: number, radius: number): string {
  const far = box - EDGE;
  const middle = box / 2;
  const r = Math.min(radius, middle - EDGE);
  const turn = (x: number, y: number) => `A${r} ${r} 0 0 1 ${x} ${y}`;
  return [
    `M${middle} ${EDGE}`,
    `H${far - r}${turn(far, EDGE + r)}`,
    `V${far - r}${turn(far - r, far)}`,
    `H${EDGE + r}${turn(EDGE, far - r)}`,
    `V${EDGE + r}${turn(EDGE + r, EDGE)}`,
    `H${middle}`,
  ].join("");
}
