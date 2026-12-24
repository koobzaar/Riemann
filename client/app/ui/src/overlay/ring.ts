// The ring around a piece: the gold held, against its price.

/** The room between a piece of `side` and its ring, and the ring's stroke, in design px. */
export const ringOf = (side: number) => (side >= 70 ? { gap: 6, stroke: 3.5 } : { gap: 5, stroke: 2.5 });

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
