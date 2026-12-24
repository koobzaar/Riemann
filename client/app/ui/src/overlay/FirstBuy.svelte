<script lang="ts">
  import type { First } from "../lib/types";
  import Piece from "./Piece.svelte";

  let { first }: { first: First } = $props();
</script>

<div class="first">
  <Piece piece={first.slot.piece} size={54} ring={first.slot.ring ?? 0} coin={first.slot.coin} lead />
  <div>
    <div class="muted small">{first.title}</div>
    <div class="name">{first.name}</div>
    {#if first.text}<div class="muted small">{first.text}</div>{/if}
  </div>
</div>

<style>
  .first {
    display: flex;
    gap: 16px;
    align-items: center;
    margin: 20px 0 0 5px;
    padding-bottom: 18px;
    border-bottom: 1px solid var(--line);
  }
  .name {
    font-size: 20px;
  }
</style>
