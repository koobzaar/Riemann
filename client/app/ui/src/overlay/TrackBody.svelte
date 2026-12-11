<script lang="ts">
  import type { Track, Tile as Item } from "../lib/types";
  import Eyebrow from "./Eyebrow.svelte";
  import Footer from "./Footer.svelte";
  import { clickable, hoverable } from "./regions.svelte";
  import Steps from "./Steps.svelte";
  import Tile from "./Tile.svelte";

  let { track, strings }: { track: Track; strings: Record<string,string> } = $props();
  const info = (tile: Item) =>
    tile.ledger ? { titled: tile.ledger, icon: tile.icon, letter: tile.letter } : null;

  const starter = $derived(track.steps.find(s => s.coin && s.step !== "owned"));
  const route = $derived(track.steps.filter(s => !s.coin));
  const hero = $derived(track.hero);
  const options = $derived(hero ? [hero, ...track.footer.choices] : []);
  const peak = $derived(Math.max(...options.map(c => Math.abs(c.tile.delta ?? 0))));
  let preview = $state<Item | null>(null);
  const pick = $derived(options.find(c => c.tile === preview) ?? hero);
  const later = $derived(route.filter(s => s.step === "future").map(s =>
    hero && pick && s.id === pick.tile.id ? hero.tile : s));
</script>

{#if starter}
  <div class="starter">
    <Tile tile={starter} size={40} />
    <div>
      <small>{strings["graph.start"]}</small>
      <b>{starter.name}</b>
      {#if track.tear_next}<small>{track.tear_next[0]}</small>
      {:else if track.tear_for}<small>{strings["graph.stack"]} {track.tear_for}</small>{/if}
    </div>
  </div>
{/if}
{#if hero && pick}
  <Eyebrow label={pick === hero ? hero.label : strings["graph.preview"] ?? ""} tone="muted" />
  {#key pick.tile.id}
    <div class="hero" {@attach hoverable(info(pick.tile))}>
      <Tile tile={pick.tile} size={50} hover={false} />
      <div>
        <div class="name">{pick.tile.name}</div>
        {#if pick.stat}
          <b class="tone-{pick.stat[1]}">{pick.stat[0]} {strings["graph.wr"]}</b>
        {/if}
      </div>
    </div>
    {#if pick.tile.reason}<div class="reason">{pick.tile.reason}</div>{/if}
  {/key}
  {#if hero.tie && hero === pick}
    <small class="tie">{hero.tie[0].label} {hero.tie[0].tile.name}</small>
  {/if}
  {#if options.length > 1}
    <h3>{track.footer.or_label}</h3>
    {#each options.filter(c => c !== pick) as choice (choice.tile.id)}
      {@const tile = choice.tile}
      <button onclick={() => preview = choice === hero ? null : tile}
        {@attach clickable} {@attach hoverable(info(tile))}>
        <Tile {tile} size={32} hover={false} />
        <span class="copy"><b>{tile.name}</b><small>{tile.reason}</small></span>
        {#if choice.stat && tile.delta !== null}
          <span class="plot tone-{choice.stat[1]}">
            <i class:negative={tile.delta < 0} style:width="{peak ? 50*Math.abs(tile.delta)/peak : 0}%"></i>
          </span>
          <b class="tone-{choice.stat[1]}">{choice.stat[0]}</b>
        {/if}
      </button>
    {/each}
  {/if}
{/if}
{#if later.length || !hero || track.open_slots || track.target > 3}
  <h3>{pick && later.length ? (strings["graph.after"] ?? "") + " " + pick.tile.name : track.heading[0]}<span>{track.count}</span></h3>
  {#each later as tile, index (index)}
    <div class="future" {@attach hoverable(info(tile))}>
      <Tile {tile} size={25} hover={false} />
      <b>{tile.name}</b><small>{tile.reason}</small>
    </div>
  {/each}
  {#if !later.length || track.open_slots}
    <div class="track"><Steps steps={route} target={track.target} open={track.open_slots} /></div>
  {/if}
{/if}
{#if track.swaps}
  {@const [heading, rows] = track.swaps}
  <hr />
  <Eyebrow label={heading[0]} tone={heading[1]} />
  {#each rows as swap, index (index)}
    <div class="swap">
      <Tile tile={swap.sell} size={26} />
      <b class="arrow">â†’</b>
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
  .starter, .hero, button, .future {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .starter {
    padding: 0 2px 11px;
    margin-bottom: 10px;
    border-bottom: 1px solid var(--hairline);
    font-size: 17px;
  }
  .hero { gap: 14px; margin: 9px 3px; }
  .name { font: 24px/1.08 Georgia, serif; letter-spacing: -.65px; }
  .hero b { display: block; margin-top: 4px; font-size: 16px; }
  .reason { font-size: 15px; }
  h3 {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    margin: 10px 0 4px;
    color: var(--muted);
    font-size: 14px;
    font-weight: 600;
  }
  h3::after { content: ""; height: 1px; flex: 1; background: var(--hairline); }
  h3 span { order: 1; font-size: 12px; }
  small { display: block; font-size: 13px; color: var(--muted); }
  .tie { margin-top: 4px; color: var(--tear-text); }
  button {
    width: 100%;
    padding: 5px 0;
    background: transparent;
    border: 0;
    border-radius: 7px;
    text-align: left;
    color: inherit;
    font: inherit;
    font-size: 14px;
    cursor: pointer;
  }
  button:hover { background: var(--card-fill); }
  .copy { flex: 1; }
  .plot {
    position: relative;
    flex: none;
    width: 48px;
    height: 5px;
    background: var(--hairline);
    border-radius: 5px;
  }
  .plot::after {
    content: "";
    position: absolute;
    height: 11px;
    left: 50%;
    top: -3px;
    border-left: 1px solid var(--silver);
  }
  i { position: absolute; left: 50%; height: 100%; border-radius: 5px; background: currentColor; }
  .negative { left: auto; right: 50%; }
  .future { margin: 6px 0; font-size: 14px; }
  .future b { flex: 1; }
  .future small { width: 45%; }
  .track { margin: 12px 0; }
  .hero, button, .reason { animation: appear .22s ease-out; }
  @keyframes appear { from { opacity: 0; transform: translateY(3px); } }
  .said { display: flex; flex-direction: column; min-width: 0; }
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
