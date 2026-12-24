<script lang="ts">
  import type { Effect } from "../lib/types";
  import Piece from "./Piece.svelte";
  import Slots from "./Slots.svelte";

  let { effect }: { effect: Effect } = $props();
</script>

<article class="card">
  <div class="name">{effect.title}</div>
  <p class="text">{effect.text}</p>
  {#if effect.slots.length > 0}<div class="slots"><Slots slots={effect.slots} size={40} /></div>{/if}
  {#each effect.changes as change, index (index)}
    <div class="change" class:extra={index > 1}>
      <Piece piece={change.piece} size={30} />
      <span class="said"><span>{change.piece.name}</span>{#if change.detail}<span class="muted small">{change.detail}</span>{/if}</span>
      <span class="figure tone-{change.tone}">{change.value}</span>
    </div>
  {/each}
  {#if effect.trio}
    <div class="rule"></div>
    <div class="trio">
      <span class="pieces">
        {#each effect.trio.pieces as [piece, held], index (index)}
          <span class:missing={!held}><Piece {piece} size={38} /></span>
        {/each}
      </span>
      <span class="said"><span class="strong">{effect.trio.title}</span><span class="muted">{effect.trio.text}</span></span>
    </div>
  {/if}
  {#if effect.place}
    <div class="extra">
      <div class="rule"></div>
      <p class="muted small">{effect.place}</p>
    </div>
  {/if}
</article>

<style>
  .text {
    margin-top: 7px;
    text-wrap: balance;
  }
  .slots {
    margin: 16px 0 8px;
  }
  .change {
    display: grid;
    grid-template-columns: 30px 1fr auto;
    gap: 0 12px;
    align-items: center;
    min-height: 40px;
  }
  .said {
    display: grid;
    line-height: 1.28;
    text-wrap: balance;
  }
  .trio {
    display: flex;
    gap: 16px;
    align-items: center;
  }
  .pieces {
    display: flex;
    flex: none;
  }
  .pieces > span {
    position: relative;
    border-radius: 50%;
    box-shadow: 0 0 0 2.5px var(--panel);
  }
  .pieces > span + span {
    margin-left: -10px;
  }
  .missing {
    box-shadow: none !important;
  }
  .missing :global(.piece) {
    background: none;
  }
  .missing :global(.piece > *) {
    opacity: 0.32;
    filter: grayscale(1);
  }
  .missing::after {
    content: "";
    position: absolute;
    inset: 0;
    border: 2px dashed var(--muted);
    border-radius: 50%;
  }
</style>
