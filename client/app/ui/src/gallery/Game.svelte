<script lang="ts">
  import type { View } from "../lib/types";
  import { shopArea, stageOf } from "../overlay/layout";

  // Outlines of what the game draws, where crates/testdata/recorded/geometry.md measured it.
  let { game }: { game: { view: View } } = $props();

  let width = $state(1920);
  let height = $state(1080);
  const view = $derived(game.view);
  const stage = $derived(stageOf(width, height));
  const arena = $derived(view.mode === "arena");
  const middle = $derived(stage.width / 2);
  const shop = $derived(shopArea(stage));
  const shopping = $derived(view.cards.length === 0 && view.panel !== null && view.panel.body.layout !== "strip");
  const faces = $derived(
    view.cards.map((card) => {
      const id = view.badges.find((badge) => badge.card.left === card.left)?.id ?? "";
      return { card, piece: view.offer?.why.find((why) => why.piece.id === id)?.piece ?? null };
    }),
  );
</script>

<svelte:window bind:innerWidth={width} bind:innerHeight={height} />

<svg viewBox="0 0 {stage.width} {stage.height}" style:width="{width}px" style:height="{height}px" aria-hidden="true">
  <g class="hud">
    <rect x={middle - 402} y={stage.height - 95} width="132" height="95" rx="8" />
    <circle cx={middle - 238} cy={stage.height - 53} r="42" />
    <rect x={middle - 212} y={stage.height - 97} width="312" height="97" rx="10" />
    <rect x={middle + 106} y={stage.height - 97} width="140" height="97" rx="8" />
    {#if arena}
      <rect x={middle - 190} y="0" width="378" height="100" rx="10" />
      <rect x={stage.width - 250} y="187" width="250" height="663" rx="10" />
    {:else}
      <rect x={stage.width - 278} y={stage.height - 278} width="278" height="278" rx="10" />
      <rect x={stage.width - 360} y="0" width="360" height="56" rx="10" />
      {#each { length: 4 }, index (index)}<circle cx="35" cy={201 + index * 86} r="27" />{/each}
    {/if}
  </g>
  {#if shopping}
    <g class="shop">
      <rect x={shop.left} y={shop.top} width={shop.right - shop.left} height={shop.bottom - shop.top} rx="10" />
      {#each { length: 40 }, index (index)}
        <rect x={shop.left + 110 + (index % 10) * 42} y={shop.top + 170 + Math.floor(index / 10) * 62} width="32" height="32" rx="4" />
      {/each}
    </g>
  {/if}
  {#each faces as { card, piece }, index (index)}
    <g class="card" transform="translate({card.left} {card.top})">
      <rect width={card.right - card.left} height={card.bottom - card.top} rx="26" />
      {#if piece?.icon}<image href={piece.icon} x={(card.right - card.left) / 2 - 66} y="56" width="132" height="132" />{/if}
      <text x={(card.right - card.left) / 2} y="240">{piece?.name ?? "?"}</text>
    </g>
    <rect class="hud" x={(card.left + card.right) / 2 - 35} y={card.bottom + 24} width="70" height="42" rx="4" />
  {/each}
</svg>

<style>
  svg {
    position: absolute;
    top: 0;
    left: 0;
    background: #46545c;
  }
  .hud,
  .hud * {
    fill: #0b1220a8;
  }
  .shop rect {
    fill: #ffffff14;
  }
  .shop rect:first-child {
    fill: #0a1a24ea;
  }
  .card rect {
    fill: #0b1a20;
    stroke: #aab3bd;
    stroke-width: 3;
  }
  text {
    fill: #f3efe2;
    font: 600 21px Georgia, serif;
    text-anchor: middle;
  }
</style>
