<script lang="ts">
  import type { Snippet } from "svelte";
  import { clickable } from "./regions.svelte";

  // What a block is called, on top of it. A click folds it or opens it.
  let { open, onclick, children }: { open: boolean; onclick: () => void; children: Snippet } = $props();
</script>

<button class="tab" class:open {onclick} aria-expanded={open} {@attach clickable}>
  {@render children()}
  <svg viewBox="0 0 11 7" aria-hidden="true"><path d={open ? "M1 6l4.5-4.5L10 6" : "M1 1l4.5 4.5L10 1"} /></svg>
</button>

<style>
  .tab {
    position: relative;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    border-radius: 18px;
    padding: 0 15px 0 20px;
    background: var(--panel);
    font-size: 14.5px;
    font-weight: 600;
  }
  .open {
    margin-bottom: -1px;
    border-radius: 17px 17px 0 0;
  }
  /* The curve that joins the tab to what is under it. */
  .open::after {
    content: "";
    position: absolute;
    bottom: 0;
    left: calc(100% - 0.5px);
    width: 18px;
    height: 18px;
    background: radial-gradient(circle at 100% 0, transparent 17.6px, var(--panel) 18.1px);
  }
  svg {
    flex: none;
    width: 11px;
    height: 7px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
