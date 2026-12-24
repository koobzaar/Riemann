<script lang="ts">
  import type { Table } from "../lib/types";
  import { hoverable } from "./regions.svelte";
  import Scale from "./Scale.svelte";

  let { table, focus }: { table: Table; focus: string | null } = $props();
  const columns = $derived(
    ["1fr", ...(table.zero === null ? [] : ["72px"]), ...table.columns.map(() => "46px")].join(" "),
  );
</script>

<article class="card" style:--columns={columns}>
  <div class="line heads muted">
    <span></span>
    {#if table.zero !== null}<span class="axis"><span style:left="{table.zero * 100}%">0</span></span>{/if}
    {#each table.columns as column, index (index)}<span class="cell">{column}</span>{/each}
  </div>
  {#each table.rows as row, index (index)}
    <div class="line" class:on={focus === row.id} {@attach hoverable(`pick:${row.id}`)}>
      <span class="said"><span class="strong">{row.name}</span><span class="muted small">{row.detail}</span></span>
      {#if table.zero !== null}<Scale spread={row.spread} tone={row.values[0]?.[1] ?? "plain"} zero={table.zero} />{/if}
      {#each row.values as [text, tone], index (index)}<span class="cell tone-{tone}" class:figure={index === 0}>{text}</span>{/each}
    </div>
  {/each}
</article>

<style>
  .line {
    display: grid;
    grid-template-columns: var(--columns);
    gap: 0 12px;
    align-items: center;
    min-height: 54px;
    margin: 0 -10px;
    border-radius: 14px;
    padding: 5px 10px;
    transition: background 0.15s;
  }
  .line :global(.scale) {
    margin: -5px 0;
  }
  .on {
    background: var(--fill);
  }
  .heads {
    min-height: 22px;
    padding-block: 0;
    font-size: 13px;
  }
  .axis {
    position: relative;
    height: 18px;
  }
  .axis span {
    position: absolute;
    transform: translateX(-50%);
  }
  .cell {
    text-align: right;
    white-space: nowrap;
  }
  .heads .cell {
    justify-self: end;
  }
  .said {
    display: grid;
    line-height: 1.2;
  }
</style>
