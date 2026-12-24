<script lang="ts">
  import { send } from "../lib/bridge";
  import type { Note } from "../lib/types";
  import Piece from "./Piece.svelte";
  import { clickable } from "./regions.svelte";

  let { notes }: { notes: Note[] } = $props();

  function act(item: string | null) {
    send({ kind: "want", item }).then((refused) => refused && console.error(refused));
  }
</script>

{#each notes as note, index (index)}
  <div class="note">
    {#if note.piece}
      <Piece
        piece={note.piece}
        size={34}
        mark={note.mark === "refused" ? "refused" : null}
        look={note.mark === "plain" ? "plain" : "out"}
      />
    {/if}
    <span class="said"><span class="strong">{note.title}</span><span class="muted">{note.text}</span></span>
    {#if note.action}
      {@const { label, item } = note.action}
      <button class="act" onclick={() => act(item)} {@attach clickable}>{label}</button>
    {/if}
  </div>
{/each}

<style>
  .note {
    display: flex;
    align-items: center;
    gap: 11px;
    font-size: 14px;
    line-height: 1.28;
  }
  .said {
    display: grid;
    flex: 1;
  }
  .said .muted {
    text-wrap: balance;
  }
  .act {
    flex: none;
    padding: 6px 0;
    font-weight: 600;
    text-decoration: underline;
    text-decoration-thickness: 1px;
    text-underline-offset: 3px;
  }
</style>
