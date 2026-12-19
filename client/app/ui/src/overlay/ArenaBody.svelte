<script lang="ts">
  import type { ArenaBody, Tile as Item } from "../lib/types";
  import Eyebrow from "./Eyebrow.svelte";
  import Footer from "./Footer.svelte";
  import { hoverable } from "./regions.svelte";
  import Tile from "./Tile.svelte";

  let { arena }: { arena: ArenaBody } = $props();
  const info = (tile: Item) =>
    tile.ledger ? { titled: tile.ledger, icon: tile.icon, letter: tile.letter } : null;
  const hero = $derived(arena.hero);
</script>

{#if arena.champion}
  <div class="champion">
    <Tile tile={arena.champion.tile} size={34} hover={false} />
    <div class="said">
      <b class="fit">{arena.champion.tile.name}</b>
      <small class="fit">{arena.champion.label}</small>
    </div>
  </div>
{/if}
<div class="context">
  <Eyebrow label={arena.phase} tone="gold" />
  {#if arena.opponent}
    <div class="opponent">
      <small class="fit">{arena.opponent.label}</small>
      <span class="faces">
        {#each arena.opponent.champions as face (face.id)}<Tile tile={face} size={24} hover={false} />{/each}
      </span>
    </div>
    {#each arena.opponent.seen as player (player.champion.id)}
      <div class="seen">
        <Tile tile={player.champion} size={22} hover={false} />
        {#each player.augments as augment (augment.id)}<Tile tile={augment} size={22} />{/each}
      </div>
    {/each}
  {/if}
  <small class="fit">{arena.mix}</small>
  {#if arena.penetration}<small class="fit">{arena.penetration}</small>{/if}
  {#if arena.partial}<small class="warn">{arena.partial}</small>{/if}
  {#if arena.run}<p class="run">{arena.run}</p>{/if}
  {#if arena.notice}<p class="notice">{arena.notice}</p>{/if}
</div>
{#if hero}
  <Eyebrow label={hero.label} tone="muted" />
  <div class="hero" {@attach hoverable(info(hero.tile))}>
    <Tile tile={hero.tile} size={50} hover={false} />
    <div class="said">
      <div class="name">{hero.tile.name}</div>
      {#if hero.stat}<b class="tone-{hero.stat[1]}">{hero.stat[0]}</b>{/if}
    </div>
  </div>
  {#if hero.games}<div class="reason">{hero.games}</div>{/if}
{/if}
{#if arena.choices.length}
  <h3>{arena.or_label}</h3>
  {#each arena.choices as choice (choice.tile.id)}
    <div class="choice" {@attach hoverable(info(choice.tile))}>
      <Tile tile={choice.tile} size={32} hover={false} />
      <span class="said"><b class="fit">{choice.tile.name}</b><small class="fit">{choice.tile.reason}</small></span>
      {#if choice.stat}<b class="stat tone-{choice.stat[1]}">{choice.stat[0]}</b>{/if}
    </div>
  {/each}
{/if}
{#if arena.route}
  <h3><span class="tone-{arena.route.heading[1]}">{arena.route.heading[0]}</span><span class="count">{arena.route.count}</span></h3>
  <div class="route">
    {#each arena.route.steps as step (step.id)}<Tile tile={step} size={36} />{/each}
  </div>
  <small>{arena.route.detail}</small>
{/if}
{#if arena.swap}
  {@const swap = arena.swap}
  <div class="swap">
    <Tile tile={swap.sell} size={26} />
    <b class="arrow">→</b>
    <Tile tile={swap.buy} size={26} />
    <span class="said">
      <span class="headline fit">{swap.headline}</span>
      <span class="detail fit tone-{swap.detail[1]}" class:ready={swap.ready}>{swap.detail[0]}</span>
    </span>
  </div>
{/if}
{#if arena.boots.kind !== "none"}
  <div class="boots"><Footer footer={{ or_label: "", choices: [], boots: arena.boots, defense: null }} /></div>
{/if}
{#if arena.augments.length}
  <h3>{arena.augments_label}</h3>
  <div class="augments">
    {#each arena.augments as augment (augment.id)}
      <span class="augment" title={`${augment.name} · ${augment.reason}`}>
        <Tile tile={augment} size={28} /><small class="fit">{augment.name}</small>
      </span>
    {/each}
  </div>
  {#if arena.augments_note}<small class="warn">{arena.augments_note}</small>{/if}
{/if}

<style>
  .champion, .hero, .choice, .opponent, .swap, .augment {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .champion {
    padding: 0 2px 10px;
    margin-bottom: 8px;
    border-bottom: 1px solid var(--hairline);
  }
  .champion b { font-size: 17px; }
  .said { display: flex; flex-direction: column; min-width: 0; flex: 1; }
  .context { display: flex; flex-direction: column; gap: 3px; margin-bottom: 8px; }
  .opponent { justify-content: space-between; }
  .faces { display: flex; gap: 3px; }
  .seen { display: flex; align-items: center; gap: 4px; }
  small { display: block; font-size: 13px; color: var(--muted); }
  .warn, .notice { color: var(--tear-text); }
  .run, .notice { margin: 4px 0 0; font-size: 13px; font-weight: 600; }
  .run { color: var(--gold); }
  .hero { gap: 14px; margin: 9px 3px; }
  .name { font: 24px/1.08 Georgia, serif; letter-spacing: -.65px; }
  .hero b { display: block; margin-top: 4px; font-size: 16px; }
  .reason { font-size: 14px; color: var(--muted); }
  h3 {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 10px 0 4px;
    color: var(--muted);
    font-size: 14px;
    font-weight: 600;
  }
  h3::after { content: ""; height: 1px; flex: 1; background: var(--hairline); order: 1; }
  h3 .count { order: 2; font-size: 12px; }
  .choice { padding: 4px 0; font-size: 14px; }
  .stat { font-size: 14px; }
  .route { display: flex; gap: 6px; margin: 4px 0; }
  .swap { gap: 6px; height: 36px; margin-top: 8px; }
  .arrow { color: var(--muted); font-size: 12px; }
  .headline { font-size: 12px; font-weight: 700; }
  .detail { font-size: 10px; }
  .detail.ready { font-weight: 700; }
  .boots { margin-top: 6px; }
  .augments { display: grid; grid-template-columns: 1fr 1fr; gap: 5px 10px; }
  .augment { gap: 6px; min-width: 0; }
  .augment small { color: inherit; }
</style>
