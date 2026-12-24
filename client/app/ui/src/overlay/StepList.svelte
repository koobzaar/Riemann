<script lang="ts">
  import { send } from "../lib/bridge";
  import type { Steps } from "../lib/types";
  import Piece from "./Piece.svelte";
  import { clickable, hoverable } from "./regions.svelte";

  let { steps, focus }: { steps: Steps; focus: string | null } = $props();

  function want(item: string) {
    send({ kind: "want", item }).then((refused) => refused && console.error(refused));
  }
</script>

{#if steps.rows.length > 0}
  <div class="title muted strong">{steps.title}</div>
  {#each steps.rows as row, index (index)}
    <svelte:element
      this={steps.pickable ? "button" : "div"}
      class="step"
      class:on={focus === row.piece.id}
      class:spare-2={index > 0}
      role={steps.pickable ? "button" : undefined}
      onclick={steps.pickable ? () => want(row.piece.id) : undefined}
      {@attach hoverable(`item:${row.piece.id}`)}
      {@attach steps.pickable && clickable}
    >
      <Piece piece={row.piece} size={28} coin={row.coin} />
      <span class="strong fit">{row.piece.name}</span>
      <span class="muted detail">{row.detail}</span>
    </svelte:element>
  {/each}
{/if}

<style>
  .title {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 14px 0 6px;
    font-size: 14px;
  }
  .title::after {
    content: "";
    flex: 1;
    height: 1px;
    background: var(--line);
  }
  .step {
    display: grid;
    grid-template-columns: 28px auto 1fr;
    gap: 0 11px;
    align-items: center;
    width: calc(100% + 16px);
    height: 35px;
    margin: 0 -8px;
    border-radius: 12px;
    padding: 0 8px;
    transition: background 0.15s;
  }
  button.step:hover,
  .step.on {
    background: var(--fill);
  }
  .detail {
    text-align: right;
    white-space: nowrap;
  }
</style>
