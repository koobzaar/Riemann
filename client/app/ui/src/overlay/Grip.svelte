<script lang="ts">
  import { grabbed } from "./grab";
  import { resized } from "./layout";

  // The corner that makes every block larger or smaller at once.
  let {
    size,
    width,
    height,
    scale,
    onsize,
    ondrop,
  }: {
    size: number;
    /** Of the block it is the corner of, on the stage. */
    width: number;
    height: number;
    scale: number;
    onsize: (size: number) => void;
    ondrop: (keep: boolean) => void;
  } = $props();

  let from = { size: 1, width: 1, height: 1 };
  const grab = grabbed({
    slack: 0,
    scale: () => scale,
    start: () => (from = { size, width, height }),
    move: (by) => onsize(resized(from.size, by, from.width, from.height)),
    drop: (keep) => ondrop(keep),
  });
</script>

<div class="grip" {@attach grab}>
  <svg viewBox="0 0 30 30" aria-hidden="true"><path d="M24.6 10a19 19 0 0 1-14.6 14.6" /></svg>
</div>

<style>
  .grip {
    position: absolute;
    right: 0;
    bottom: 0;
    width: 30px;
    height: 30px;
    color: var(--muted);
    cursor: nwse-resize;
    opacity: 0.6;
  }
  .grip:hover {
    color: var(--text);
    opacity: 1;
  }
  svg {
    display: block;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.6;
    stroke-linecap: round;
  }
</style>
