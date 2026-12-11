<script lang="ts">
  import type { Tile as TileData } from "../lib/types";
  import Tile from "./Tile.svelte";

  let { steps, target, open }: { steps: TileData[]; target: number; open: number } = $props();

  const size = $derived(target <= 3 ? 44 : target <= 5 ? 36 : 34);
  const compact = $derived(target > 3);
</script>

<div class="steps" class:compact>
  {#each steps as step, index (index)}
    {#if index > 0}
      <span class="link" class:done={steps[index - 1]?.step === "owned"} class:after-coin={steps[index - 1]?.coin}
      ></span>
    {/if}
    <Tile tile={step} size={step.coin ? Math.round(size * 0.78) : size} />
  {/each}
  {#each { length: open }, slot (slot)}
    {#if steps.length > 0 || slot > 0}<span class="link"></span>{/if}
    <span class="slot" style:--size="{size}px"></span>
  {/each}
</div>

<style>
  .steps {
    display: flex;
    align-items: center;
    padding-left: 3px;
  }
  .link {
    flex: none;
    width: 16px;
    height: 2px;
    margin: 0 4px;
    border-radius: 1px;
    background: var(--hairline);
  }
  .compact .link {
    width: 10px;
    margin: 0 3px;
  }
  .link.after-coin {
    width: 12px;
  }
  .link.done {
    background: var(--gold);
  }
  .slot {
    flex: none;
    box-sizing: border-box;
    width: var(--size);
    height: var(--size);
    border: 1px solid var(--hairline);
    border-radius: 7px;
  }
</style>
