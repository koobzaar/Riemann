import type { View } from "../lib/types";

const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;

/** The strip opens into the panel, or the panel closes into it: the one change that moves. */
export const opensOrCloses = (from: View, to: View): boolean =>
  from.cards.length === 0 &&
  to.cards.length === 0 &&
  from.panel !== null &&
  to.panel !== null &&
  (from.panel.body.layout === "strip") !== (to.panel.body.layout === "strip");

export const animated = (from: View, to: View): boolean =>
  "startViewTransition" in document && opensOrCloses(from, to) && !still();
