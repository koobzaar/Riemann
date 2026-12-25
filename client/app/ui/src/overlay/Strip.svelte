<script lang="ts">
  import { send } from "../lib/bridge";
  import type { DesignPoint, Offline, Strip } from "../lib/types";
  import Block from "./Block.svelte";
  import { PANEL_WIDTH } from "./layout";
  import Notes from "./Notes.svelte";
  import Piece from "./Piece.svelte";
  import Quiet from "./Quiet.svelte";
  import { clickable } from "./regions.svelte";

  let {
    strip,
    offline,
    at,
    zoom,
    scale,
    onmove,
    ondrop,
    height = $bindable(0),
  }: {
    strip: Strip;
    offline: Offline | null;
    at: DesignPoint;
    zoom: number;
    scale: number;
    onmove: (to: DesignPoint) => void;
    ondrop: (keep: boolean) => void;
    height?: number;
  } = $props();

  function open() {
    send({ kind: "toggle_panel" }).then((refused) => refused && console.error(refused));
  }
</script>

<Block look="strips" {at} {zoom} width={PANEL_WIDTH} {scale} {onmove} {ondrop} bind:height>
  <button class="strip answer" class:inverted={strip.ready} aria-expanded="false" onclick={open} {@attach clickable}>
    {#if strip.slot}
      <Piece piece={strip.slot.piece} size={46} ring={strip.slot.ring} coin={strip.slot.coin} lead />
    {/if}
    <span class="said">
      <span class="name">{strip.title}</span>
      {#if strip.detail}<span class="muted small">{strip.detail}</span>{/if}
    </span>
    {#if strip.chip}<span class="chip">{strip.chip[0]}<b>{strip.chip[1]}</b></span>{/if}
  </button>
  {#if strip.note}<div class="aside" {@attach clickable}><Notes notes={[strip.note]} /></div>{/if}
  {#if offline}<Quiet {offline} />{/if}
</Block>

<style>
  :global(.block.strips) {
    display: grid;
    gap: 12px;
    justify-items: start;
  }
  .strip {
    display: flex;
    align-items: center;
    gap: 18px;
    width: 100%;
    min-height: 72px;
    border-radius: 26px;
    padding: 12px 12px 12px 18px;
    background: var(--panel);
    box-shadow: var(--shade);
    view-transition-name: panel;
  }
  .said {
    display: grid;
    line-height: 1.2;
  }
  .name {
    font-size: 19px;
  }
  .chip {
    flex: none;
    margin-left: auto;
    border-radius: 15px;
    padding: 7px 13px 8px;
    background: var(--fill);
    color: var(--muted);
    line-height: 1.18;
    text-align: center;
  }
  .chip b {
    display: block;
    color: var(--text);
    font-size: 16px;
  }
  .aside {
    width: 100%;
    border-radius: 26px;
    padding: 13px 18px;
    background: var(--panel);
    box-shadow: var(--shade);
  }
</style>
