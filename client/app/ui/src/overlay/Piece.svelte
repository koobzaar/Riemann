<script lang="ts">
  import type { Coin, Piece } from "../lib/types";
  import Itself from "./Piece.svelte";
  import { type Holding, justFilled, outline, ringOf } from "./ring";

  let {
    piece,
    size,
    ring = null,
    coin = null,
    mark = null,
    look = "plain",
    lead = false,
  }: {
    /** `null` is an empty slot. */
    piece: Piece | null;
    size: number;
    /** The share of its price the player holds, in percent. */
    ring?: number | null;
    coin?: Coin | null;
    mark?: "done" | "refused" | null;
    look?: "plain" | "later" | "out";
    /** The one the panel leads with: it moves along when the strip opens into the panel. */
    lead?: boolean;
  } = $props();

  /** The address that failed to load: the letter stands in until there is another. */
  let failed = $state<string | null>(null);
  const icon = $derived(piece?.icon && piece.icon !== failed ? piece.icon : null);
  /** The gold was reached while this piece was up: it celebrates once. */
  let filled = $state(false);
  let before: Holding | null = null;
  $effect(() => {
    const now = { item: piece?.id ?? null, ring };
    if (justFilled(before, now)) filled = true;
    else if (before?.item !== now.item || (now.ring ?? 0) < 100) filled = false;
    before = now;
  });
  const { gap, stroke } = $derived(ringOf(size));
  const box = $derived(size + gap * 2);
  const path = $derived(outline(box, piece?.shape === "square" ? size * 0.24 + gap - 1.5 : box / 2));
  const coinSize = $derived(size >= 70 ? 28 : size >= 40 ? 21 : 17);
</script>

<span class="piece {piece?.shape ?? 'empty'} {look}" class:lead class:filled style:--side="{size}px">
  {#if piece}
    {#if icon}
      <img src={icon} alt={piece.name} draggable="false" onerror={() => (failed = icon)} />
    {:else}
      <span class="letter" role="img" aria-label={piece.name}>{piece.letter}</span>
    {/if}
  {/if}
  {#if ring !== null}
    <svg class="ring" class:full={ring >= 100} style:--gap="{gap}px" viewBox="0 0 {box} {box}" stroke-width={stroke} aria-hidden="true">
      <path class="track" d={path} />
      {#if ring > 0}<path class="held" d={path} pathLength="100" stroke-dasharray="{Math.min(ring, 100)} 200" />{/if}
      {#if filled}<path class="wave" d={path} /><path class="wave second" d={path} />{/if}
    </svg>
    {#if filled}<span class="gleam" aria-hidden="true"></span>{/if}
  {/if}
  {#if mark}
    <svg class="mark {mark}" viewBox="0 0 19 19" aria-hidden="true">
      <circle cx="9.5" cy="9.5" r="8.5" />
      <path d={mark === "done" ? "M5.8 9.8l2.5 2.5 4.9-5.3" : "M6.6 6.6l5.8 5.8M12.4 6.6l-5.8 5.8"} />
    </svg>
  {/if}
  {#if coin}
    <span class="coin {coin.state}">
      <Itself piece={coin.piece} size={coinSize} />
      {#if coin.state === "stacking"}
        {@const around = coinSize + 8}
        <svg class="turning" viewBox="0 0 {around} {around}" aria-hidden="true">
          <circle cx={around / 2} cy={around / 2} r={around / 2 - 1} pathLength="100" />
        </svg>
      {/if}
    </span>
  {/if}
</span>

<style>
  .piece {
    position: relative;
    display: block;
    flex: none;
    width: var(--side);
    height: var(--side);
  }
  .piece > img,
  .letter {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 24%;
  }
  .round > img,
  .round > .letter,
  .glyph > .letter {
    border-radius: 50%;
  }
  .glyph {
    border-radius: 50%;
    background: var(--disc);
  }
  .glyph > img {
    padding: 7%;
    border-radius: 0;
  }
  .letter {
    display: grid;
    place-items: center;
    background: var(--disc);
    color: #f6f7f9;
    font: 400 calc(var(--side) * 0.5) / 1 var(--serif);
  }
  .empty {
    border-radius: 24%;
    background: var(--fill);
  }
  .later > :is(img, .letter) {
    opacity: 0.58;
    filter: saturate(0.8);
  }
  .out > :is(img, .letter) {
    opacity: 0.5;
    filter: grayscale(1);
  }
  .lead {
    view-transition-name: lead;
  }

  .ring {
    position: absolute;
    inset: calc(var(--gap) * -1);
    width: calc(100% + var(--gap) * 2);
    height: calc(100% + var(--gap) * 2);
    overflow: visible;
    fill: none;
    stroke-linecap: round;
  }
  .track {
    stroke: var(--line);
  }
  .held {
    stroke: var(--text);
    transition: stroke-dasharray 0.6s cubic-bezier(0.3, 0.7, 0.2, 1);
  }
  .full .held {
    stroke: var(--up);
  }

  /* The ring closes first (0.6 s), then the piece answers. */
  .filled > :is(img, .letter) {
    animation: pop 0.6s 0.45s cubic-bezier(0.3, 0.7, 0.2, 1);
  }
  .wave {
    stroke: var(--up);
    transform-origin: center;
    opacity: 0;
    animation: wave 0.9s 0.5s cubic-bezier(0.2, 0.7, 0.3, 1);
  }
  .wave.second {
    animation-delay: 0.68s;
  }
  .gleam {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border-radius: 24%;
    pointer-events: none;
  }
  .round > .gleam,
  .glyph > .gleam {
    border-radius: 50%;
  }
  .gleam::after {
    content: "";
    position: absolute;
    inset: -20% 0;
    background: linear-gradient(100deg, transparent 30%, #ffffffb0 50%, transparent 70%);
    transform: translateX(-110%);
    animation: gleam 0.7s 0.6s ease-in-out;
  }
  @keyframes pop {
    40% {
      transform: scale(1.1);
    }
  }
  @keyframes wave {
    from {
      opacity: 0.9;
    }
    to {
      opacity: 0;
      transform: scale(1.22);
    }
  }
  @keyframes gleam {
    to {
      transform: translateX(110%);
    }
  }

  .mark {
    position: absolute;
    right: -6px;
    bottom: -6px;
    width: 19px;
    height: 19px;
  }
  .mark circle {
    fill: var(--up);
    stroke: var(--panel);
    stroke-width: 2;
  }
  .mark.refused circle {
    fill: var(--down);
  }
  .mark path {
    fill: none;
    stroke: var(--panel);
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .coin {
    position: absolute;
    left: -7px;
    top: -7px;
    border-radius: 50%;
    background: var(--panel);
    box-shadow: 0 0 0 2.5px var(--panel);
  }
  .coin.waiting {
    filter: grayscale(1);
  }
  .coin.waiting > :global(.piece > img) {
    opacity: 0.55;
  }
  .turning {
    position: absolute;
    inset: -4px;
    fill: none;
    stroke: var(--stacking);
    stroke-width: 2;
    stroke-dasharray: 7 5.5;
    stroke-linecap: round;
    animation: turn 2.4s cubic-bezier(0.2, 0.6, 0.2, 1);
  }
  @keyframes turn {
    from {
      transform: rotate(-1turn);
    }
  }
</style>
