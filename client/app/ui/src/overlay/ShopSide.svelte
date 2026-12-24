<script lang="ts">
  import type { GameMode, PanelView } from "../lib/types";
  import AgainstCard from "./AgainstCard.svelte";
  import { fitted } from "./fit";
  import { chosen, SHOP } from "./focus";
  import Guard from "./Guard.svelte";
  import { besideShop, shopArea, type Stage } from "./layout";
  import type { DesignPoint } from "../lib/types";
  import { hoverable } from "./regions.svelte";
  import WhyPanel from "./WhyPanel.svelte";

  let {
    panel,
    at,
    stage,
    mode,
    focus,
    faded,
    open,
  }: {
    panel: PanelView;
    /** Where the panel is. */
    at: DesignPoint;
    stage: Stage;
    mode: GameMode | null;
    focus: string | null;
    /** The mouse is over the shop, whose descriptions open here. */
    faded: boolean;
    open: boolean;
  } = $props();

  const column = $derived(besideShop(at, stage, mode));
  const shop = $derived(shopArea(stage));
  const why = $derived(chosen(panel.why, focus));
</script>

<div
  class="shop"
  style:transform="translate({shop.left}px, {shop.top}px)"
  style:width="{shop.right - shop.left}px"
  style:height="{shop.bottom - shop.top}px"
  {@attach hoverable(SHOP)}
></div>
<aside
  class:faded
  style:transform="translate({column.x}px, {column.y}px)"
  style:width="{column.width}px"
  {@attach fitted(column.room, why, panel.against, open)}
>
  {#if why}<Guard fresh={panel}><WhyPanel {why} {open} /></Guard>{/if}
  {#if panel.against}<Guard fresh={panel}><AgainstCard against={panel.against} alone={why === null} /></Guard>{/if}
</aside>

<style>
  .shop {
    position: absolute;
    top: 0;
    left: 0;
    pointer-events: none;
  }
  aside {
    position: absolute;
    top: 0;
    left: 0;
    display: grid;
    gap: 12px;
    transition: opacity 0.18s;
  }
  .faded {
    opacity: 0.1;
  }
</style>
