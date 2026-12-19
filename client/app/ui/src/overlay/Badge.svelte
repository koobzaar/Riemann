<script lang="ts">
  import type { BadgeView } from "../lib/types";
  import { cardHover } from "./regions.svelte";
  import MiniIcon from "./MiniIcon.svelte";

  let { badge, strings = {} }: { badge: BadgeView; strings?: Record<string,string> } = $props();

  const card = $derived(badge.card);
  const cardWidth = $derived(card.right - card.left);
  // Wider than its card on a small client, so the words still fit.
  const width = $derived(Math.max(120, cardWidth * 0.9));
</script>

<div
  class="badge"
  style:max-height="{Math.max(0, card.top-14)}px"
  class:first={badge.first}
  class:trap={badge.trap}
  style:left="{(card.left + card.right) / 2 - width / 2}px"
  style:top="{card.top - 10}px"
  style:width="{width}px"
>
  <div class="head">
    {#if badge.rank}<b class:positive={badge.first && !badge.trap && !badge.close_call} class="tone-{badge.rank[1]}">{badge.rank[0]}</b>{/if}
    {#if badge.close_call}<b class="tone-tie">{badge.close_call}</b>{/if}
    <span class="fit tone-{badge.value[1]}">{badge.value[0]}</span>
  </div>
  <div class="title">
    {#if badge.icon}<MiniIcon url={badge.icon} letter={badge.name} size={22} />{/if}
    <strong class="fit">{badge.name}</strong>
  </div>
  {#if badge.why[0]}
    {@const line = badge.why[0]}
    <div class="why">
      <MiniIcon url={line.icon_url} letter={line.letter} size={30} />
      <span>{line.text}</span>
      {#if line.value && !badge.power_ranked}<b class="tone-{line.tone}">{line.value}</b>{/if}
    </div>
  {/if}
  {#if badge.stats}
    <div class="stats">{badge.stats_label ?? strings["graph.wr"]}<b class="tone-{badge.stats[1]}">{badge.stats[0]}</b></div>
  {/if}
</div>
<div class="target" class:highlight={badge.first} style:left="{card.left}px" style:top="{card.top}px"
  style:width="{cardWidth}px" style:height="{card.bottom-card.top}px" {@attach cardHover}>
  {#if badge.first}<div class="card-ring" style:border-radius="{cardWidth * 0.12}px"></div>{/if}
</div>

<style>
  .badge {
    position: absolute;
    box-sizing: border-box;
    transform: translateY(-100%);
    background: #22242afc;
    color: var(--panel-text);
    --panel-text: #f6f7f9;
    --muted: #c5c9d2;
    --teal: #88e2ad;
    --down: #ffaaa9;
    --zero: #c5c9d2;
    padding: 12px 15px;
    border-radius: 15px;
    font-size: 16px;
    overflow: hidden;
    animation: reveal .2s ease-out;
  }
  .first {
    background: var(--panel-bg);
    --panel-text: #191b20;
    --muted: #575e69;
    --teal: #12683d;
    --down: #a33336;
    --zero: #606771;
  }
  .trap .head b { color: var(--down); }
  .positive { color: var(--teal); }
  .head, .stats, .why { display: flex; align-items: center; gap: 7px; }
  .head, .stats { font-size: 15px; }
  .head b { white-space: nowrap; }
  .head span, .stats b { margin-left: auto; }
  .title { display: flex; align-items: center; gap: 7px; margin: 3px 0 6px; }
  strong { min-width: 0; font-size: 19px; }
  .why span { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .why b { white-space: nowrap; }
  .stats { margin-top: 6px; }
  .stats b { font-size: 18px; }
  .target { position: absolute; pointer-events: none; }
  .card-ring { position: absolute; inset: -4px; border: 2px solid #fafafc; }
  .highlight::before {
    content: "";
    position: absolute;
    top: -19px;
    left: calc(50% - 7px);
    width: 14px;
    height: 14px;
    background: var(--panel-bg);
    transform: rotate(45deg);
  }
  @keyframes reveal { from { opacity: 0; } }
</style>
