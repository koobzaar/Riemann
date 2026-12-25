<script lang="ts">
  import type { Snippet } from "svelte";
  import type { DesignPoint } from "../lib/types";
  import { grabbed } from "./grab";

  // A part of the overlay that the player drags by any point of it.
  let {
    look,
    at,
    width,
    zoom,
    scale,
    onmove,
    ondrop,
    height = $bindable(0),
    children,
    ...fit
  }: {
    look: string;
    /** Its top left corner, on the stage. */
    at: DesignPoint;
    /** In its own px, as its height: `zoom` is what one takes of the stage. */
    width: number;
    zoom: number;
    /** Window px in a design px. */
    scale: number;
    onmove: (to: DesignPoint) => void;
    ondrop: (keep: boolean) => void;
    height?: number;
    children: Snippet;
    [attachment: symbol]: (element: HTMLElement) => void;
  } = $props();

  let from: DesignPoint = { x: 0, y: 0 };
  const grab = grabbed({
    slack: 12,
    scale: () => scale,
    start: () => (from = at),
    move: (by) => onmove({ x: from.x + by.x, y: from.y + by.y }),
    drop: (keep) => ondrop(keep),
  });
</script>

<section
  class="block {look}"
  style:width="{width}px"
  style:transform="translate({at.x}px, {at.y}px) scale({zoom})"
  bind:offsetHeight={height}
  {@attach grab}
  {...fit}
>
  {@render children()}
</section>

<style>
  .block {
    position: absolute;
    top: 0;
    left: 0;
    transform-origin: 0 0;
    touch-action: none;
  }
</style>
