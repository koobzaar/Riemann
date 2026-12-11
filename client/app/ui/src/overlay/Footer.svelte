<script lang="ts">
  import type { Footer } from "../lib/types";
  import { hoverable } from "./regions.svelte";
  import Tile from "./Tile.svelte";

  let { footer }: { footer: Footer } = $props();

  const boots = $derived(footer.boots);
  const defense = $derived(footer.defense);
  const defenseInfo = $derived.by(() => {
    if (defense === null) return null;
    const lead = defense.chips.find((chip) => chip.best) ?? defense.chips[0];
    return { titled: defense.ledger, icon: lead?.tile.icon ?? null, letter: lead?.tile.letter ?? "" };
  });
</script>

{#if boots.kind !== "none"}
  <div class="boots">
    {#if boots.kind === "split"}
      {#each boots.lines as line, index (index)}
        <div class="boot">
          <Tile tile={line.tile} size={34} />
          <div><b>{line.title}</b><small>{line.reason}</small></div>
        </div>
      {/each}
    {:else}
      <div class="boot">
        <Tile tile={boots.tile} size={34} />
        <div><b>{boots.label} · {boots.tile.name}</b><small>{boots.tile.reason}</small></div>
      </div>
    {/if}
  </div>
{/if}
{#if defense}
  <div class="defense" {@attach hoverable(defenseInfo)}>
    <b>{defense.label}</b>
    <small>{defense.context}</small>
    <div class="grid">
      {#each defense.chips as chip, index (index)}
        <span class:best={chip.best}>
          {chip.tile.name}
          <strong>{chip.ratio}</strong>
        </span>
      {/each}
    </div>
  </div>
{/if}

<style>
  .boots, .defense {
    border-top: 1px solid var(--hairline);
    padding-top: 10px;
    margin-top: 10px;
    font-size: 13px;
  }
  .boots, .boot {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .boot { flex: 1; }
  small {
    display: block;
    font-size: 12px;
    margin-top: 2px;
    color: var(--muted);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(3,1fr);
    gap: 5px;
    margin-top: 7px;
  }
  span {
    padding: 6px 0;
    border-radius: 7px;
    background: var(--card-fill);
    text-align: center;
    color: var(--muted);
    font-size: 12px;
  }
  strong { display: block; }
  .best { background: #26272b; color: white; }
</style>
