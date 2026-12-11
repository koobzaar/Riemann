<script lang="ts">
  import type { BadgeView } from "../lib/types";
  import MiniIcon from "./MiniIcon.svelte";

  let { badge }: { badge: BadgeView } = $props();

  const card = $derived(badge.card);
  const cardWidth = $derived(card.right - card.left);
  // Wider than its card on a small client, so the words still fit.
  const width = $derived(Math.max(120, cardWidth * 0.9));
</script>

<div
  class="badge"
  class:first={badge.first}
  class:trap={badge.trap}
  style:left="{(card.left + card.right) / 2 - width / 2}px"
  style:top="{card.top - 10}px"
  style:width="{width}px"
>
  <div class="head">
    {#if badge.rank}<span class="rank tone-{badge.rank[1]}">{badge.rank[0]}</span>{/if}
    <span class="value fit tone-{badge.value[1]}">{badge.value[0]}</span>
    {#if badge.close_call}<span class="tie">{badge.close_call}</span>{/if}
  </div>
  <div class="bar">
    {#if badge.fill !== null}<div class="fill" style:width="{badge.fill * 100}%"></div>{/if}
  </div>
  {#if badge.stats}<div class="stats fit tone-{badge.stats[1]}">{badge.stats[0]}</div>{/if}
  {#if badge.why.length > 0}
    <ul class="why">
      {#each badge.why as line, index (index)}
        <li>
          <MiniIcon url={line.icon_url} letter={line.letter} size={18} />
          {#if line.value}<b class="tone-{line.tone}">{line.value}</b>{/if}
          <span class="fit" class:muted={line.tone === "muted"}>{line.text}</span>
        </li>
      {/each}
    </ul>
  {/if}
</div>
{#if badge.first}
  <div
    class="card-ring"
    style:left="{card.left - 3}px"
    style:top="{card.top - 3}px"
    style:width="{cardWidth + 6}px"
    style:height="{card.bottom - card.top + 6}px"
    style:border-radius="{cardWidth * 0.15}px"
  ></div>
{/if}

<style>
  .badge {
    position: absolute;
    box-sizing: border-box;
    transform: translateY(-100%);
    padding: 10px;
    border: 1.5px solid var(--panel-edge);
    border-radius: 10px;
    background: var(--panel-bg);
    color: var(--panel-text);
  }
  /* The first place keeps its gold even when it is also a popular trap. */
  .trap {
    border-color: var(--down);
  }
  .first {
    border-color: var(--gold);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 20px;
    font-size: 13px;
    font-weight: 700;
  }
  .rank {
    flex: none;
  }
  .value {
    flex: 1;
    text-align: right;
  }
  .tie {
    flex: none;
    margin-left: -4px;
    font-size: 12px;
    color: var(--gold);
  }
  .first .tie {
    color: var(--gold-hi);
  }
  .bar {
    height: 6px;
    margin-top: 8px;
    border-radius: 3px;
    background: var(--bar-track);
    overflow: hidden;
  }
  .fill {
    height: 100%;
    border-radius: 3px;
    background: var(--bar-fill);
    transform-origin: left;
    animation: grow 0.5s cubic-bezier(0.33, 1, 0.68, 1);
  }
  .first .fill {
    background: var(--gold);
  }
  .stats {
    height: 18px;
    margin-top: 4px;
    font-size: 11px;
    font-weight: 700;
    line-height: 18px;
  }
  .why {
    margin: 8px 0 0;
    padding: 0;
    list-style: none;
    font-size: 12px;
  }
  .why li {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 22px;
  }
  .why b {
    flex: none;
  }
  .muted {
    color: var(--muted);
  }
  .card-ring {
    position: absolute;
    box-sizing: border-box;
    border: 3px solid var(--gold);
    pointer-events: none;
    animation: breathe 0.9s ease-in-out 0.5s 2;
  }
  @keyframes grow {
    from {
      transform: scaleX(0);
    }
  }
</style>
