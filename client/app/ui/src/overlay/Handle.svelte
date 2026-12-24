<script lang="ts">
  import type { Snippet } from "svelte";
  import { drag, send } from "../lib/bridge";
  import type { DesignPoint } from "../lib/types";
  import { clickable } from "./regions.svelte";

  // A click opens or closes the panel; a press that travels drags it. `onmove` gets the wanted
  // spot during a drag; `ondrop(true)` keeps where it is, `ondrop(false)` goes back.
  let {
    at,
    scale,
    open,
    look,
    onmove,
    ondrop,
    children,
  }: {
    /** Where the thing it drags is. */
    at: DesignPoint;
    scale: number;
    open: boolean;
    look: string;
    onmove: (to: DesignPoint) => void;
    ondrop: (keep: boolean) => void;
    children: Snippet;
  } = $props();

  /** Design pixels the pointer travels before a press becomes a drag: a quick click slides a little. */
  const DRAG_START = 12;
  let pressed: { id: number; x: number; y: number; from: DesignPoint; moved: boolean } | null = null;

  function down(event: PointerEvent) {
    if (event.button !== 0 || pressed !== null || !(event.currentTarget instanceof HTMLElement)) return;
    pressed = { id: event.pointerId, x: event.clientX, y: event.clientY, from: at, moved: false };
    event.currentTarget.setPointerCapture(event.pointerId);
    drag(true).catch((error: unknown) => console.error("drag", error));
  }

  function follow(event: PointerEvent) {
    if (pressed === null) return;
    const dx = event.clientX - pressed.x;
    const dy = event.clientY - pressed.y;
    if (!pressed.moved && Math.max(Math.abs(dx), Math.abs(dy)) < DRAG_START * scale) return;
    pressed.moved = true;
    onmove({ x: pressed.from.x + dx / scale, y: pressed.from.y + dy / scale });
  }

  function release(commit: boolean) {
    if (pressed === null) return;
    const moved = pressed.moved;
    pressed = null;
    drag(false).catch((error: unknown) => console.error("drag", error));
    if (moved) {
      ondrop(commit);
    } else if (commit) {
      send({ kind: "toggle_panel" }).then((refused) => refused && console.error(refused));
    }
  }

  const ours = (event: PointerEvent) => pressed !== null && event.pointerId === pressed.id;

  function move(event: PointerEvent) {
    if (!ours(event)) return;
    follow(event);
    // A release outside the window may never reach the page: the next move shows it.
    if ((event.buttons & 1) === 0) release(true);
  }

  function up(event: PointerEvent) {
    if (!ours(event)) return;
    follow(event);
    release(true);
  }

  function lost(event: PointerEvent) {
    if (ours(event)) release((event.buttons & 1) === 0);
  }

  // Gone mid-drag (the panel hid, or opened): Rust must not keep holding the mouse.
  $effect(() => () => release(false));
</script>

<button
  class="handle {look}"
  onpointerdown={down}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={() => release(false)}
  onlostpointercapture={lost}
  aria-expanded={open}
  {@attach clickable}
>
  {@render children()}
</button>

<style>
  .handle {
    touch-action: none;
  }
</style>
