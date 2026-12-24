<script lang="ts">
  import type { WhyCard, WhyRow } from "../lib/types";
  import Piece from "./Piece.svelte";
  import Scale from "./Scale.svelte";

  let { why, open }: { why: WhyCard; /** Every source of the number, or only the largest. */ open: boolean } = $props();
  const damage = $derived(why.columns[1] !== "");
  const share = (value: number) => `${value * 100}%`;
</script>

{#snippet line(row: WhyRow, total: boolean)}
  <div class="line" class:total>
    {#if row.piece}<Piece piece={row.piece} size={24} />{/if}
    <span class:alone={row.piece === null}>{row.text}{#if row.detail}{" "}<span class="muted small">{row.detail}</span>{/if}</span>
    <span class="bar"><i class={row.tone} style:left={share(row.bar[0])} style:width={share(row.bar[1])}></i></span>
    <span class="figure tone-{total ? 'plain' : row.tone}">{row.points}</span>
    {#if damage}<span class="muted second">{row.damage}</span>{/if}
  </div>
{/snippet}

<article class="card why" class:damage>
  <div class="row head">
    <Piece piece={why.piece} size={40} />
    <div class="name">{why.title}</div>
    {#if why.total && why.rows.length === 0}
      <span class="sum"><b class="tone-{why.total.tone}">{why.total.points}</b><span class="muted small">{why.total.text}</span></span>
    {/if}
  </div>
  {#if why.total && why.rows.length > 0}
    <div class="line heads muted">
      <span class="alone"></span><span class="bar"></span><span>{why.columns[0]}</span>{#if damage}<span>{why.columns[1]}</span>{/if}
    </div>
    {#if open && why.rows.length > why.brief.length}
      <div class="in-full">{#each why.rows as row, index (index)}{@render line(row, false)}{/each}</div>
      <div class="in-few">{#each why.brief as row, index (index)}{@render line(row, false)}{/each}</div>
    {:else}
      {#each open ? why.rows : why.brief as row, index (index)}{@render line(row, false)}{/each}
    {/if}
    {@render line(why.total, true)}
  {/if}
  {#if why.versus}
    {@const { lines, zero, text, tie } = why.versus}
    <div class="extra">
      <div class="rule"></div>
      <div class="versus">
        {#each lines as [name, spread], index (index)}
          <span class="fit" class:strong={index === 0}>{name}</span><Scale {spread} tone="up" {zero} />
        {/each}
      </div>
    </div>
    <p class="muted small said">{text}{#if tie}{". "}<span class="tone-tie">{tie}</span>{/if}</p>
  {/if}
  {#if why.facts.length > 0}
    <div class="spare-4">
      <div class="rule"></div>
      <dl>
        {#each why.facts as fact, index (index)}
          <div><dt class="muted">{fact.label}</dt><dd class="tone-{fact.tone}">{fact.value}</dd></div>
        {/each}
      </dl>
    </div>
  {/if}
  {#each why.notes as note, index (index)}<p class="small said tone-{note.tone}" class:extra={note.tone === "muted"}>{note.text}</p>{/each}
</article>

<style>
  .why {
    --bar: 78px;
    --columns: 24px 1fr var(--bar) 42px;
    container-type: inline-size;
  }
  .why.damage {
    --columns: 24px 1fr var(--bar) 42px 48px;
  }
  .head {
    gap: 13px;
    margin-bottom: 6px;
  }
  .head .name {
    flex: 1;
    font-size: 22px;
  }
  .sum {
    display: grid;
    justify-items: end;
    line-height: 1.15;
  }
  .sum b {
    font-size: 19px;
  }
  .line {
    display: grid;
    grid-template-columns: var(--columns);
    gap: 0 9px;
    align-items: center;
    min-height: 28px;
  }
  .alone {
    grid-column: span 2;
  }
  .heads {
    min-height: 20px;
    font-size: 13px;
  }
  .heads > span {
    justify-self: end;
    white-space: nowrap;
  }
  .second {
    text-align: right;
  }
  .total {
    margin-top: 5px;
    border-top: 1px solid var(--line);
    padding-top: 7px;
    font-weight: 600;
  }
  .bar {
    position: relative;
    height: 12px;
  }
  .bar i {
    position: absolute;
    top: 0;
    min-width: 3px;
    height: 12px;
    border-radius: 5px;
    background: var(--up-soft);
    transition:
      left 0.35s,
      width 0.35s;
  }
  .bar .down {
    background: var(--down-soft);
  }
  .bar .zero {
    visibility: hidden;
  }
  .total .bar i {
    background: var(--text);
  }
  .versus {
    display: grid;
    grid-template-columns: fit-content(62%) 1fr;
    grid-auto-rows: 24px;
    gap: 0 14px;
    align-items: center;
  }
  .said {
    margin-top: 7px;
  }
  dl {
    display: grid;
    gap: 5px;
  }
  dl > div {
    display: flex;
    justify-content: space-between;
    gap: 12px;
  }
  dd {
    font-weight: 600;
    text-align: right;
  }
  /* Beside the cards there is no room for the bars and the words. */
  @container (width < 340px) {
    .line {
      grid-template-columns: 24px 1fr 42px;
    }
    .damage .line {
      grid-template-columns: 24px 1fr 42px 52px;
    }
    .bar {
      display: none;
    }
  }
</style>
