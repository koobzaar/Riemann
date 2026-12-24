<script lang="ts">
  import type { GoldLine, Hero } from "../lib/types";
  import Piece from "./Piece.svelte";

  let { hero, lead }: { hero: Hero; lead: boolean } = $props();
</script>

{#snippet price(gold: GoldLine | null)}
  {#if gold}<span class={gold.ready ? "tone-up strong" : ""}>{gold.text}</span>{/if}
{/snippet}

<div class="hero">
  <Piece piece={hero.slot.piece} size={76} ring={hero.slot.ring ?? 0} coin={hero.slot.coin} {lead} />
  <div>
    <div class="name">{hero.slot.piece?.name ?? ""}</div>
    {#if hero.value}
      <div class="number">
        <span class="big tone-{hero.tone}">{hero.value}</span>
        <span class="beside muted"><span>{hero.unit}</span>{@render price(hero.gold)}</span>
      </div>
    {:else}
      <div class="muted">{@render price(hero.gold)}</div>
    {/if}
  </div>
</div>
{#if hero.reason}<div>{hero.reason}</div>{/if}
{#if hero.tie}<div class="tone-tie">{hero.tie}</div>{/if}

<style>
  .hero {
    display: grid;
    grid-template-columns: 76px 1fr;
    gap: 0 17px;
    align-items: center;
    margin: 22px 0 12px 6px;
  }
  .number {
    display: flex;
    align-items: flex-end;
    gap: 10px;
    margin-top: 4px;
  }
  .beside {
    display: grid;
    padding-bottom: 4px;
    font-size: 14.5px;
    line-height: 1.22;
    white-space: nowrap;
  }
</style>
