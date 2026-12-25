<script lang="ts">
  import { send } from "../lib/bridge";
  import type { Rivals } from "../lib/types";
  import Piece from "./Piece.svelte";
  import { hoverable } from "./regions.svelte";
  import Scale from "./Scale.svelte";

  let { list, focus }: { list: Rivals; focus: string | null } = $props();

  const WIDTH = 84;
  /** The two labels over the scale would touch: they go to the two sides instead. */
  const close = $derived(list.axis !== null && (list.axis.best - list.axis.zero) * WIDTH < 26);

  function want(item: string) {
    send({ kind: "want", item }).then((refused) => refused && console.error(refused));
  }
</script>

{#if list.rows.length > 0}
  <div class="rivals" class:scaled={list.axis !== null}>
    <div class="head muted strong" class:alone={list.axis === null}>
      <span>{list.title}</span>
      {#if list.axis}
        <span class="axis" class:close>
          <span style:left="{list.axis.zero * 100}%">0</span>
          <span style:left="{list.axis.best * 100}%">{list.axis.label}</span>
        </span>
      {/if}
    </div>
    {#each list.rows as row, index (index)}
      {@const key = `item:${row.piece.id}`}
      <svelte:element
        this={list.pickable ? "button" : "div"}
        class="rival"
        class:on={focus === row.piece.id}
        class:spare-3={index > 1}
        role={list.pickable ? "button" : undefined}
        onclick={list.pickable ? () => want(row.piece.id) : undefined}
        {@attach hoverable(key)}
      >
        <Piece piece={row.piece} size={36} coin={row.coin} />
        <span class="said"><span class="strong">{row.piece.name}</span><span class="muted small">{row.detail}</span></span>
        {#if list.axis}<Scale spread={row.spread} tone={row.tone} zero={list.axis.zero} best={list.axis.best} />{/if}
        <span class="figure tone-{row.tone}">{row.value}{#if row.unit}<span class="unit">{row.unit}</span>{/if}</span>
      </svelte:element>
    {/each}
  </div>
{/if}

<style>
  .rivals {
    --columns: 36px 1fr 44px;
    margin-top: 16px;
  }
  .scaled {
    --columns: 36px 1fr 84px 44px;
  }
  .head {
    display: grid;
    grid-template-columns: 1fr 84px 44px;
    gap: 0 11px;
    align-items: end;
    height: 20px;
    font-size: 14px;
  }
  .head.alone {
    grid-template-columns: 1fr;
  }
  .unit {
    display: block;
    color: var(--muted);
    font-size: 13px;
    font-weight: 400;
    line-height: 1.1;
  }
  .axis {
    position: relative;
    height: 18px;
    font-size: 13px;
    font-weight: 400;
  }
  .axis span {
    position: absolute;
    transform: translateX(-50%);
  }
  .axis.close span:first-child {
    transform: translateX(-100%);
  }
  .axis.close span:last-child {
    transform: none;
  }
  .rival {
    display: grid;
    grid-template-columns: var(--columns);
    gap: 0 11px;
    align-items: center;
    width: calc(100% + 16px);
    min-height: 47px;
    margin: 0 -8px;
    border-radius: 14px;
    padding: 4px 8px;
    transition: background 0.15s;
  }
  .rival:hover,
  .rival.on {
    background: var(--fill);
  }
  .rival :global(.scale) {
    margin: -4px 0;
  }
  .rival.on :global(.scale s) {
    background: color-mix(in oklab, var(--muted) 45%, transparent);
  }
  .said {
    display: grid;
    line-height: 1.2;
  }
</style>
