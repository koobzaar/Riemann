<script lang="ts">
  import type { Step } from "../lib/types";
  import Piece from "./Piece.svelte";
  import { hoverable } from "./regions.svelte";

  let { boots }: { boots: Step[] } = $props();
</script>

<div class="rule"></div>
<div class="boots">
  {#each boots as pair, index (index)}
    <div {@attach hoverable(`item:${pair.piece.id}`)}>
      <Piece piece={pair.piece} size={38} coin={pair.coin} />
      <span class="said"><span class="strong">{pair.piece.name}</span><span class="muted small">{pair.detail}</span></span>
    </div>
  {/each}
</div>

<style>
  .boots {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
    gap: 10px 14px;
  }
  .boots > div {
    display: flex;
    gap: 11px;
    align-items: center;
    line-height: 1.22;
  }
  .said {
    display: grid;
  }
</style>
