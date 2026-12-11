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

{#if footer.choices.length > 0 || boots.kind !== "none"}
  <hr />
  {#if footer.choices.length > 0 || boots.kind === "compact" || boots.kind === "named"}
    <div class="row">
      {#if footer.choices.length > 0}
        <span class="label">{footer.or_label}</span>
        {#each footer.choices as choice, index (index)}
          <span class="choice">
            <Tile tile={choice.tile} size={26} />
            {#if choice.stat}<b class="tone-{choice.stat[1]}">{choice.stat[0]}</b>{/if}
          </span>
        {/each}
      {/if}
      {#if boots.kind === "named"}
        <span class="label boots-label">{boots.label}</span>
        <Tile tile={boots.tile} size={26} />
        <span class="name fit">{boots.tile.name}</span>
      {:else if boots.kind === "compact"}
        <span class="label right">{boots.label}</span>
        <Tile tile={boots.tile} size={26} />
      {/if}
    </div>
  {/if}
  {#if boots.kind === "split"}
    {#each boots.lines as line, index (index)}
      <div class="row split">
        <Tile tile={line.tile} size={26} />
        <span class="lines">
          <span class="fit">{line.title}</span>
          <span class="reason fit">{line.reason}</span>
        </span>
      </div>
    {/each}
  {/if}
{/if}
{#if defense}
  <div class="row defense" {@attach hoverable(defenseInfo)}>
    <span class="label">{defense.label}</span>
    {#each defense.chips as chip, index (index)}
      <span class="chip">
        <Tile tile={chip.tile} size={22} hover={false} />
        <b class:best={chip.best}>{chip.ratio}</b>
      </span>
    {/each}
  </div>
{/if}

<style>
  hr {
    margin: 0 0 12px;
    border: none;
    border-top: 1px solid var(--hairline);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 26px;
    font-size: 12px;
  }
  .row + .row {
    margin-top: 8px;
  }
  .label {
    flex: none;
    color: var(--muted);
  }
  .boots-label {
    width: 40px;
  }
  .right {
    margin-left: auto;
  }
  .choice {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .name {
    margin-left: 2px;
    font-size: 13px;
  }
  .split {
    gap: 10px;
  }
  .lines {
    display: flex;
    flex-direction: column;
    min-width: 0;
    line-height: 16px;
  }
  .reason {
    color: var(--muted);
    font-size: 11px;
  }
  .defense {
    gap: 12px;
    margin-top: 10px;
    min-height: 22px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .chip b {
    color: var(--muted);
    font-size: 13px;
  }
  .chip b.best {
    color: var(--gold);
  }
</style>
