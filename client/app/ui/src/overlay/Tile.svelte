<script lang="ts">
  import { toneColor } from "../lib/tone";
  import type { Tile } from "../lib/types";
  import { hoverable } from "./regions.svelte";

  // `hover: false` when a larger piece around the tile shows its ledger instead.
  let { tile, size, hover = true }: { tile: Tile; size: number; hover?: boolean } = $props();

  let broken = $state<string | null>(null);
  const icon = $derived(tile.icon !== broken ? tile.icon : null);
  const ring = $derived(tile.ring ?? (tile.step === "next" ? "gold" : null));
  const info = $derived(
    hover && tile.ledger ? { titled: tile.ledger, icon: tile.icon, letter: tile.letter } : null,
  );
</script>

<span
  class="tile"
  class:coin={tile.coin}
  class:future={tile.step === "future"}
  class:next={tile.step === "next"}
  style:--size="{size}px"
  style:--ring={ring && toneColor(ring)}
  {@attach hoverable(info)}
>
  {#if icon}
    <img src={icon} alt="" draggable="false" onerror={() => (broken = icon)} />
  {:else}
    <span class="letter">{tile.letter}</span>
  {/if}
  {#if ring}<span class="ring"></span>{/if}
  {#if tile.step === "owned"}
    <svg class="check" viewBox="0 0 18 18" aria-hidden="true">
      <circle cx="9" cy="9" r="8" />
      <path d="M5 9l3 3 5-6" />
    </svg>
  {/if}
</span>

<style>
  .tile {
    position: relative;
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    width: var(--size);
    height: var(--size);
    border-radius: 7px;
    background: var(--icon-empty);
  }
  .coin {
    border-radius: 50%;
    background: var(--tear-fill);
  }
  img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    border-radius: inherit;
  }
  .letter {
    color: var(--panel-text);
    font-weight: 700;
    font-size: max(10px, calc(var(--size) * 0.3));
  }
  .future img {
    filter: saturate(0.35) brightness(0.5);
  }
  .future .letter {
    color: var(--muted);
  }
  .ring {
    position: absolute;
    inset: -5px;
    border: 2px solid var(--ring);
    border-radius: 9px;
    pointer-events: none;
  }
  .coin .ring {
    border-radius: 50%;
  }
  .next .ring {
    animation: breathe 0.9s ease-in-out 2;
  }
  .check {
    position: absolute;
    right: -8px;
    bottom: -8px;
    width: 18px;
    height: 18px;
  }
  .check circle {
    fill: var(--teal);
    stroke: var(--panel-bg);
    stroke-width: 2;
  }
  .check path {
    fill: none;
    stroke: var(--panel-bg);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
