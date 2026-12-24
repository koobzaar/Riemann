<script lang="ts">
  import { send } from "../lib/bridge";
  import type { BuildCard, Picker } from "../lib/types";
  import BootsPair from "./BootsPair.svelte";
  import FirstBuy from "./FirstBuy.svelte";
  import Notes from "./Notes.svelte";
  import Piece from "./Piece.svelte";
  import { clickable, hoverable } from "./regions.svelte";
  import TileRow from "./TileRow.svelte";

  let { picker }: { picker: Picker } = $props();

  function pick(ids: string[]) {
    send({ kind: "select_build", ids }).then((refused) => refused && console.error(refused));
  }
</script>

{#snippet card(build: BuildCard, best: boolean)}
  <button
    class="build"
    class:inverted={best}
    onclick={() => pick(build.ids)}
    {@attach clickable}
    {@attach hoverable(`item:${build.ids[0] ?? ""}`)}
  >
    <span class="head">
      <span class="said"><span class="strong">{build.name}</span><span class="muted small">{build.detail}</span></span>
      {#if build.value}<span class="big" class:tone-down={build.tone === "down"}>{build.value}</span>{/if}
    </span>
    <span class="track">
      {#each build.slots as slot, index (index)}
        {#if index > 0}<u></u>{/if}
        <Piece piece={slot.piece} size={42} coin={slot.coin} lead={best && index === 0 && picker.first === null} />
      {/each}
    </span>
  </button>
{/snippet}

<p class="muted">{picker.text}</p>
{#if picker.first}<FirstBuy first={picker.first} />{/if}
{#if picker.notes.length > 0}<div class="notes"><Notes notes={picker.notes} /></div>{/if}
<div class="builds">
  {#each picker.builds as build, index (index)}{@render card(build, index === 0)}{/each}
</div>
{#if picker.boots.length > 0}<div class="spare-3"><BootsPair boots={picker.boots} /></div>{/if}
{#if picker.tiles}<div class="spare-4"><TileRow tiles={picker.tiles} /></div>{/if}

<style>
  .notes {
    display: grid;
    gap: 12px;
    margin-top: 17px;
  }
  .builds {
    display: grid;
    gap: 8px;
    margin: 14px -8px 0;
  }
  .build {
    border-radius: 18px;
    padding: 12px 14px 13px;
    transition: box-shadow 0.15s;
  }
  .build:not(.inverted) {
    background: var(--fill);
  }
  .build:hover {
    box-shadow: 0 0 0 2px var(--text);
  }
  .build.inverted:hover {
    box-shadow:
      0 0 0 2px var(--best),
      inset 0 0 0 2px var(--on-best);
  }
  .head {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 12px;
    align-items: center;
  }
  .said {
    display: grid;
    line-height: 1.25;
  }
  .big {
    font-size: 29px;
  }
  .track {
    display: flex;
    align-items: center;
    margin-top: 12px;
  }
  u {
    flex: 1;
    height: 2px;
    margin: 0 7px;
    border-radius: 2px;
    background: color-mix(in oklab, var(--muted) 28%, transparent);
  }
</style>
