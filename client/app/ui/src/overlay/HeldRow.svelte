<script lang="ts">
  import type { Held } from "../lib/types";
  import Piece from "./Piece.svelte";

  let { held, size = 30 }: { held: Held; size?: number } = $props();
</script>

<div class="held">
  {#if held.pieces.length > 0}
    <span class="pieces">
      {#each held.pieces as [piece, level], index (index)}
        <span class="one"><Piece {piece} {size} />{#if level}<b>{level}</b>{/if}</span>
      {/each}
    </span>
  {/if}
  <span class="said">
    <span class="muted">{held.text}</span>
    {#if held.note}<span class="muted small">{held.note}</span>{/if}
  </span>
</div>

<style>
  .held {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px 12px;
  }
  .pieces {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .one {
    position: relative;
  }
  b {
    position: absolute;
    right: -4px;
    bottom: -5px;
    border-radius: 8px;
    padding: 0 5px;
    background: var(--panel);
    font-size: 13px;
    line-height: 1.2;
  }
  .said {
    display: grid;
    flex: 1 1 150px;
    text-wrap: balance;
  }
</style>
