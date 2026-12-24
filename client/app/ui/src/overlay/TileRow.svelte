<script lang="ts">
  import type { Tiles } from "../lib/types";

  let { tiles }: { tiles: Tiles } = $props();
</script>

<div class="rule"></div>
{#if tiles.title}<div class="strong">{tiles.title}</div>{/if}
<div class="tiles">
  {#each tiles.tiles as tile, index (index)}
    <div class:inverted={tile.best}><span class="fit">{tile.label}</span><b>{tile.value}</b></div>
  {/each}
</div>
{#if tiles.text}<p class="muted small spare-1">{tiles.text}</p>{/if}

<style>
  .tiles {
    display: flex;
    gap: 6px;
    margin-top: 10px;
  }
  .tiles > div {
    display: grid;
    flex: 1;
    border-radius: 14px;
    padding: 7px 6px 8px;
    background: var(--fill);
    color: var(--muted);
    line-height: 1.2;
    text-align: center;
  }
  .tiles > .inverted {
    background: var(--best);
    color: var(--on-best);
  }
  b {
    color: var(--text);
    font-size: 17px;
  }
  p {
    margin-top: 9px;
  }
</style>
