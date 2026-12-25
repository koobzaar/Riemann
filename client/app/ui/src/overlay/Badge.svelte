<script lang="ts">
  import type { BadgeView } from "../lib/types";
  import { badgeOver } from "./layout";
  import Piece from "./Piece.svelte";

  let { badge, height, detailed }: { badge: BadgeView; height: number; /** Room for a third line. */ detailed: boolean } =
    $props();
  const box = $derived(badgeOver(badge.card, badge.best, height));
  const card = $derived(badge.card);
</script>

{#if badge.best}
  <div
    class="frame"
    style:transform="translate({card.left}px, {card.top}px)"
    style:width="{card.right - card.left}px"
    style:height="{card.bottom - card.top}px"
  ></div>
{/if}
<div
  class="badge"
  class:best={badge.best}
  style:transform="translate({box.left}px, {box.top}px)"
  style:width="{box.right - box.left}px"
  style:height="{box.bottom - box.top}px"
>
  {#if badge.id === ""}<span class="unread">?</span>{/if}
  <span class="text">
    <span class="tag fit tone-{badge.tag_tone}">{badge.tag}</span>
    {#if badge.line}
      <span class="line">{#if badge.piece}<Piece piece={badge.piece} size={22} />{/if}<span class="two">{badge.line}</span></span>
    {/if}
    {#if detailed && badge.extra}<span class="muted small fit">{badge.extra}</span>{/if}
  </span>
  {#if badge.value}
    <span class="amount tone-{badge.tone}">
      <span class="big">{badge.value}</span>
      {#if badge.unit}<span class="unit">{badge.unit}</span>{/if}
    </span>
  {/if}
</div>

<style>
  .badge {
    --panel: #23252b;
    --text: #f6f7f9;
    --muted: #c5c9d2;
    --up: #86dcaa;
    --down: #ffaaa9;
    --tie: #f0c57c;
    --fill: #35383f;
    position: absolute;
    top: 0;
    left: 0;
    display: flex;
    gap: 14px;
    align-items: center;
    border-radius: 22px;
    padding: 0 18px 1px;
    background: var(--panel);
    box-shadow: 0 8px 18px #05091366;
    color: var(--text);
  }
  /* The badge of the best card is a tab on the frame around it, as the panel's is. */
  .best {
    --panel: #fafafc;
    --text: #191b20;
    --muted: #575e69;
    --up: #12683d;
    --down: #a33336;
    --tie: #895209;
    --fill: #eceef1;
    border-radius: 22px 22px 0 0;
    padding-inline: 20px;
    box-shadow: none;
  }
  .frame {
    position: absolute;
    top: 0;
    left: 0;
    border-radius: 27px;
    box-shadow: 0 0 0 5px #fafafc;
  }
  .frame::before,
  .frame::after {
    content: "";
    position: absolute;
    top: -5px;
    width: 32px;
    height: 32px;
  }
  .frame::before {
    left: -5px;
    background: radial-gradient(circle at 32px 32px, transparent 26.5px, #fafafc 27px);
  }
  .frame::after {
    right: -5px;
    background: radial-gradient(circle at 0 32px, transparent 26.5px, #fafafc 27px);
  }
  .text {
    display: grid;
    flex: 1;
    line-height: 1.25;
  }
  .tag {
    font-size: 15.5px;
    font-weight: 600;
  }
  .tag.tone-plain {
    color: var(--text);
  }
  .line {
    display: flex;
    gap: 9px;
    align-items: center;
    margin-top: 2px;
    color: var(--muted);
    font-size: 14px;
    line-height: 1.2;
  }
  .two {
    display: -webkit-box;
    overflow: hidden;
    margin-bottom: -2px;
    padding-bottom: 2px;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    text-wrap: balance;
  }
  .amount {
    display: grid;
    flex: none;
    justify-items: end;
  }
  .big {
    font-size: 34px;
  }
  .unit {
    margin-top: 2px;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.2;
  }
  .unread {
    display: grid;
    flex: none;
    place-items: center;
    width: 34px;
    height: 34px;
    border: 2px dashed var(--muted);
    border-radius: 50%;
    color: var(--muted);
    font: 20px var(--serif);
  }
</style>
