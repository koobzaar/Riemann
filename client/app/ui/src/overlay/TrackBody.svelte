<script lang="ts">
  import type { Hero, Track } from "../lib/types";
  import Eyebrow from "./Eyebrow.svelte";
  import Footer from "./Footer.svelte";
  import { hoverable } from "./regions.svelte";
  import Steps from "./Steps.svelte";
  import Tile from "./Tile.svelte";

  let { track }: { track: Track } = $props();

  const heroInfo = (hero: Hero) =>
    hero.tile.ledger ? { titled: hero.tile.ledger, icon: hero.tile.icon, letter: hero.tile.letter } : null;
</script>

{#if track.hero}
  {@const hero = track.hero}
  <Eyebrow label={hero.label} tone="gold" />
  <div class="hero" {@attach hoverable(heroInfo(hero))}>
    <Tile tile={hero.tile} size={64} hover={false} />
    <span class="said">
      <span class="name fit">{hero.tile.name}</span>
      {#if hero.stat}<span class="stat tone-{hero.stat[1]}">{hero.stat[0]}</span>{/if}
      {#if hero.games}<span class="games">{hero.games}</span>{/if}
    </span>
  </div>
  {#if hero.tie}
    {@const [other, value] = hero.tie}
    <div class="tie">
      <b>{other.label}</b>
      <Tile tile={other.tile} size={22} />
      <span class="fit">{other.tile.name}</span>
      {#if value}<b class="value">{value}</b>{/if}
    </div>
  {/if}
{/if}
<Eyebrow label={track.heading[0]} tone={track.heading[1]} count={track.count} />
<div class="track">
  <Steps steps={track.steps} target={track.target} open={track.open_slots} />
</div>
{#if track.tear_next}
  <div class="tear-label fit">{track.tear_next[0]}</div>
  <div class="tear-name fit">{track.tear_next[1]}</div>
{/if}
{#if track.swaps}
  {@const [heading, rows] = track.swaps}
  <hr />
  <Eyebrow label={heading[0]} tone={heading[1]} />
  {#each rows as swap, index (index)}
    <div class="swap">
      <Tile tile={swap.sell} size={26} />
      <b class="arrow">→</b>
      <Tile tile={swap.buy} size={26} />
      <span class="said">
        <span class="headline fit">{swap.headline}</span>
        <span class="detail fit tone-{swap.detail[1]}" class:ready={swap.ready}>{swap.detail[0]}</span>
      </span>
    </div>
  {/each}
{/if}
<Footer footer={track.footer} />

<style>
  .hero {
    display: flex;
    gap: 14px;
    margin: 6px 0 12px;
  }
  .said {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .hero .name {
    color: var(--gold-hi);
    font-size: 17px;
    font-weight: 700;
    line-height: 22px;
  }
  .stat {
    font-size: 26px;
    font-weight: 700;
    line-height: 28px;
  }
  .games {
    color: var(--muted);
    font-size: 12px;
    line-height: 14px;
  }
  .tie {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
    margin-bottom: 12px;
    padding: 0 10px;
    border-radius: 8px;
    background: var(--card-fill);
    font-size: 12px;
  }
  .tie b {
    flex: none;
    color: var(--tear-text);
  }
  .tie .value {
    margin-left: auto;
  }
  .track {
    margin: 10px 0 16px;
  }
  .tear-label {
    color: var(--tear-text);
    font-size: 12px;
    font-weight: 700;
  }
  .tear-name {
    margin: 2px 0 16px;
    font-size: 19px;
    font-weight: 700;
  }
  hr {
    margin: 0 0 10px;
    border: none;
    border-top: 1px solid var(--hairline);
  }
  .swap {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 36px;
  }
  .arrow {
    color: var(--muted);
    font-size: 12px;
  }
  .swap .said {
    margin-left: 2px;
  }
  .headline {
    font-size: 12px;
    font-weight: 700;
  }
  .detail {
    font-size: 10px;
  }
  .detail.ready {
    font-weight: 700;
  }
</style>
