<script lang="ts">
  import type { Sale } from "../lib/types";
  import Piece from "./Piece.svelte";

  let { sale, small = false }: { sale: Sale; small?: boolean } = $props();
  const size = $derived(small ? 32 : 54);
</script>

{#snippet pair()}
  <span class="pair" class:small>
    <Piece piece={sale.sell} {size} look="out" />
    <svg viewBox="0 0 34 14" aria-hidden="true"><path d="M2 7h28M24 1.5L30 7l-6 5.5" /></svg>
    <Piece piece={sale.buy.piece} {size} ring={small ? null : sale.buy.ring} coin={sale.buy.coin} lead={!small} />
  </span>
{/snippet}

{#if small}
  <div class="other">
    {@render pair()}
    <span class="said">
      <span>{sale.title}</span>
      <span class="muted small-text">{[sale.text, sale.gold?.text].filter(Boolean).join(" · ")}</span>
    </span>
    <span class="figure tone-{sale.tone}">{sale.value}</span>
  </div>
{:else}
  <div class="sale">
    {@render pair()}
    <span>
      <span class="big tone-{sale.tone}">{sale.value}</span>
      {#if sale.gold}<span class={sale.gold.ready ? "tone-up strong" : "muted"}>{sale.gold.text}</span>{/if}
    </span>
  </div>
  <div class="name">{sale.title}</div>
  {#if sale.text}<p class="muted">{sale.text}</p>{/if}
{/if}

<style>
  .sale {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0 17px;
    align-items: center;
    margin: 22px 0 14px 6px;
  }
  .sale > :last-child {
    display: grid;
  }
  .pair {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .pair.small {
    gap: 5px;
  }
  .pair svg {
    width: 34px;
    height: 14px;
    fill: none;
    stroke: var(--muted);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .pair.small svg {
    width: 18px;
    height: 8px;
  }
  p {
    margin-top: 6px;
  }
  .other {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 0 12px;
    align-items: center;
    min-height: 52px;
    line-height: 1.25;
  }
  .said {
    display: grid;
  }
  .small-text {
    font-size: 13.5px;
  }
</style>
