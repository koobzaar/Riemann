<script lang="ts">
  import type { DesignPoint, Layout, Theme, View } from "../lib/types";
  import Details from "./Details.svelte";
  import { SHOP, under } from "./focus";
  import Guard from "./Guard.svelte";
  import { inside, PANEL_WIDTH, type Stage, zoomOf } from "./layout";
  import OfferSides from "./OfferSides.svelte";
  import OpenPanel from "./OpenPanel.svelte";
  import Quiet from "./Quiet.svelte";
  import Strip from "./Strip.svelte";

  let {
    view,
    stage,
    layout,
    hovered,
    theme,
    onplace,
    ondrop,
    onfold,
  }: {
    view: View;
    stage: Stage;
    layout: Layout;
    /** The key of the region under the cursor. */
    hovered: string | null;
    theme: Theme;
    /** A drag brought something there; `ondrop` ends it. */
    onplace: (part: Partial<Layout>) => void;
    ondrop: (keep: boolean) => void;
    /** Folds the details, or keeps them open. */
    onfold: () => void;
  } = $props();

  let height = $state(0);
  const zoom = $derived(zoomOf(stage, layout.size));
  const panel = $derived(view.cards.length > 0 ? null : view.panel);
  const strip = $derived(panel?.body.layout === "strip" ? panel.body : null);
  const spot = (bar: DesignPoint | null) => inside(bar, PANEL_WIDTH * zoom, height * zoom, stage);
  const at = $derived(spot(layout.bar));

  const onmove = (to: DesignPoint) => onplace({ bar: spot(to) });
  const onsize = (size: number) => onplace({ size });
</script>

<div
  class="stage"
  class:silent={view.offline !== null}
  data-theme={theme}
  style:width="{stage.width}px"
  style:height="{stage.height}px"
  style:transform="scale({stage.scale})"
>
  {#if view.cards.length > 0}
    <OfferSides {view} {stage} zoom={Math.min(1, zoom)} hovered={under(hovered, "pick")} />
  {:else if strip}
    <Guard fresh={view}>
      <Strip {strip} offline={view.offline} {at} {zoom} scale={stage.scale} {onmove} {ondrop} bind:height />
    </Guard>
  {:else if panel}
    <Guard fresh={view}>
      <OpenPanel
        {panel}
        offline={view.offline}
        focus={under(hovered, "item")}
        {at}
        {zoom}
        {stage}
        size={layout.size}
        {onmove}
        {onsize}
        {ondrop}
        bind:height
      />
    </Guard>
    <Guard fresh={view}>
      <Details
        {panel}
        build={at}
        {zoom}
        {stage}
        {layout}
        mode={view.mode}
        focus={under(hovered, "item")}
        faded={hovered === SHOP}
        {onplace}
        {ondrop}
        {onfold}
      />
    </Guard>
  {:else if view.offline}
    <div class="alone" style:transform="translate({at.x}px, {at.y}px) scale({zoom})"><Quiet offline={view.offline} /></div>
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
    transform-origin: 0 0;
  }
</style>
