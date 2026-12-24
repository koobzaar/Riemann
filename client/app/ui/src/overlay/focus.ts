// What the cursor is over, as the key its region was registered with.

import type { WhyCard } from "../lib/types";

export const SHOP = "shop";

/** The id behind an `item:` or a `pick:` key. */
export const under = (hovered: string | null, kind: "item" | "pick"): string | null =>
  hovered?.startsWith(`${kind}:`) ? hovered.slice(kind.length + 1) : null;

/** The card of the one under the cursor, else the one the list leads with. */
export const chosen = (why: readonly WhyCard[], id: string | null): WhyCard | null =>
  why.find((card) => card.piece.id === id) ?? why[0] ?? null;
