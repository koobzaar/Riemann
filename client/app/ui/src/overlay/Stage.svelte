<script lang="ts">
  import type { DesignPoint, View } from "../lib/types";
  import { SHOP, under } from "./focus";
  import Guard from "./Guard.svelte";
  import { barUnder, panelAt, panelRoom, stripAt, type Stage } from "./layout";
  import OfferSides from "./OfferSides.svelte";
  import OpenPanel from "./OpenPanel.svelte";
  import Quiet from "./Quiet.svelte";
  import ShopSide from "./ShopSide.svelte";
  import Strip from "./Strip.svelte";

  let {
    view,
    stage,
    bar,
    hovered,
    theme,
    open,
    onmove,
    ondrop,
  }: {
    view: View;
    stage: Stage;
    /** The strip's top left corner, which the panel follows. */
    bar: DesignPoint;
    /** The key of the region under the cursor. */
    hovered: string | null;
    theme: "light" | "graphite";
    /** Every source of a number in its card, not only the largest. */
    open: boolean;
    onmove: (bar: DesignPoint) => void;
    ondrop: (keep: boolean) => void;
  } = $props();

  let height = $state(0);
  const panel = $derived(view.cards.length > 0 ? null : view.panel);
  const strip = $derived(panel?.body.layout === "strip" ? panel.body : null);
  const at = $derived(strip ? stripAt(bar, height, stage) : panelAt(bar, height, stage));
  const focus = $derived(under(hovered, "item"));

  const moveStrip = (to: DesignPoint) => onmove(stripAt(to, height, stage));
  const movePanel = (to: DesignPoint) => onmove(barUnder(panelAt(barUnder(to), height, stage)));
</script>

<div class="stage" data-theme={theme} style:width="{stage.width}px" style:height="{stage.height}px" style:transform="scale({stage.scale})">
  {#if view.cards.length > 0}
    <OfferSides {view} {stage} hovered={under(hovered, "pick")} {open} />
  {:else if strip}
    <Guard fresh={view}>
      <Strip {strip} offline={view.offline} {at} scale={stage.scale} onmove={moveStrip} {ondrop} bind:height />
    </Guard>
  {:else if panel}
    <Guard fresh={view}>
      <OpenPanel
        {panel}
        offline={view.offline}
        {focus}
        {at}
        scale={stage.scale}
        room={panelRoom(stage)}
        onmove={movePanel}
        {ondrop}
        bind:height
      />
    </Guard>
    <Guard fresh={view}>
      <ShopSide {panel} {at} {stage} mode={view.mode} {focus} faded={hovered === SHOP} {open} />
    </Guard>
  {:else if view.offline}
    <div class="alone" style:transform="translate({at.x}px, {at.y}px)"><Quiet offline={view.offline} /></div>
  {/if}
</div>

<style>
  .stage {
    position: absolute;
    top: 0;
    left: 0;
    transform-origin: 0 0;
  }
  .alone {
    position: absolute;
    top: 0;
    left: 0;
  }
</style>
