<script lang="ts">
  import type { Slot } from "../lib/types";
  import Piece from "./Piece.svelte";

  let { slots, size }: { slots: Slot[]; size: number } = $props();

  const LOOK = { owned: "plain", next: "plain", later: "later", out: "out", empty: "plain" } as const;
</script>

<div class="slots">
  {#each slots as slot, index (index)}
    <Piece
      piece={slot.piece}
      {size}
      ring={slot.place === "next" ? (slot.ring ?? 0) : null}
      coin={slot.coin}
      mark={slot.place === "owned" ? "done" : null}
      look={LOOK[slot.place]}
    />
  {/each}
</div>

<style>
  .slots {
    display: flex;
    justify-content: space-between;
  }
</style>
