<script lang="ts">
  import type { DesignPoint, GameMode, Layout, PanelView } from "../lib/types";
  import AgainstCard from "./AgainstCard.svelte";
  import Block from "./Block.svelte";
  import { fitted } from "./fit";
  import { chosen, SHOP } from "./focus";
  import Grip from "./Grip.svelte";
  import Guard from "./Guard.svelte";
  import { besideShop, inside, shopArea, type Stage, wholeRoom } from "./layout";
  import { clickable, hoverable } from "./regions.svelte";
  import Tab from "./Tab.svelte";
  import WhyPanel from "./WhyPanel.svelte";

  let {
    panel,
    build,
    zoom,
    stage,
    layout,
    mode,
    focus,
    faded,
    onplace,
    ondrop,
    onfold,
  }: {
    panel: PanelView;
    /** Where the build is. */
    build: DesignPoint;
    zoom: number;
    stage: Stage;
    layout: Layout;
    mode: GameMode | null;
    /** The item under the cursor. */
    focus: string | null;
    /** The mouse is over the shop, whose descriptions open here. */
    faded: boolean;
    onplace: (part: Partial<Layout>) => void;
    ondrop: (keep: boolean) => void;
    onfold: () => void;
  } = $props();

  let height = $state(0);
  const open = $derived(layout.details_open);
  const shop = $derived(shopArea(stage));
  const column = $derived(besideShop(build, zoom, stage, mode));
  const spot = (to: DesignPoint) => inside(to, column.width, height * zoom, stage);
  const at = $derived(layout.details ? spot(layout.details) : column);
  const room = $derived(layout.details ? wholeRoom(stage) : column.room);
  const why = $derived(open || focus !== null ? chosen(panel.why, focus) : null);
  const against = $derived(open ? panel.against : null);
</script>

<div
  class="shop"
  style:transform="translate({shop.left}px, {shop.top}px)"
  style:width="{shop.right - shop.left}px"
  style:height="{shop.bottom - shop.top}px"
  {@attach hoverable(SHOP)}
></div>
{#if panel.why.length > 0 || panel.against}
  <Block
    look="details answer {faded && open ? 'faded' : ''}"
    {at}
    {zoom}
    width={column.width / zoom}
    scale={stage.scale}
    onmove={(to) => onplace({ details: spot(to) })}
    {ondrop}
    bind:height
    {@attach fitted(room / zoom, why, against)}
  >
    <Tab open={why !== null || against !== null} onclick={onfold}><span>{panel.details}</span></Tab>
    <div class="cards">
      {#if why}<div {@attach clickable}><Guard fresh={panel}><WhyPanel {why} /></Guard></div>{/if}
      {#if against}<div {@attach clickable}><Guard fresh={panel}><AgainstCard {against} alone={why === null} /></Guard></div>{/if}
      {#if open}
        <Grip
          size={layout.size}
          width={column.width}
          height={height * zoom}
          scale={stage.scale}
          onsize={(size) => onplace({ size })}
          {ondrop}
        />
      {/if}
    </div>
  </Block>
{/if}

<style>
  .shop {
    position: absolute;
    top: 0;
    left: 0;
    pointer-events: none;
  }
  :global(.block.details) {
    transition: opacity 0.18s;
  }
  :global(.block.faded) {
    opacity: 0.1;
  }
  .cards {
    position: relative;
    display: grid;
    gap: 12px;
  }
  /* The tab goes on into the card under it. */
  .cards > :first-child :global(.card) {
    border-top-left-radius: 0;
  }
</style>
