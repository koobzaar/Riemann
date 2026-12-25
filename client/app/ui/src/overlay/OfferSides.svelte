<script lang="ts">
  import type { Offline, View } from "../lib/types";
  import Badge from "./Badge.svelte";
  import CompareTable from "./CompareTable.svelte";
  import EffectCard from "./EffectCard.svelte";
  import { fitted } from "./fit";
  import Guard from "./Guard.svelte";
  import HeldRow from "./HeldRow.svelte";
  import { BADGE, besideCards, type Column, type Stage } from "./layout";
  import Quiet from "./Quiet.svelte";
  import { hoverable } from "./regions.svelte";
  import WhyPanel from "./WhyPanel.svelte";

  let { view, stage, zoom, hovered }: { view: View; stage: Stage; zoom: number; hovered: string | null } = $props();

  const sides = $derived(besideCards(view.cards, zoom, stage, view.mode));
  const arena = $derived(view.mode === "arena");
  const bare = $derived(sides.left === null && sides.right === null);
  const height = $derived(arena ? BADGE.arena : bare ? BADGE.detailed : BADGE.plain);

  const offer = $derived(view.offer);
  const known = $derived(view.badges.some((badge) => badge.id !== "" && badge.id === hovered));
  const focus = $derived(known ? hovered : (view.badges.find((badge) => badge.best)?.id ?? offer?.why[0]?.piece.id ?? null));
  const effect = $derived(offer?.effects.find((one) => one.id === focus) ?? null);
  const why = $derived(offer?.why.find((card) => card.piece.id === focus) ?? null);
  /** The comparison stands beside the effect of the choice, or in its place. */
  const single = $derived(sides.left === null || sides.right === null);
</script>

{#snippet message(offline: Offline | null)}
  {#if offline}<Quiet {offline} />{/if}
  {#if offer?.notice}
    <article class="card notice">
      <div class="name">{offer.notice.title}</div>
      {#if offer.notice.text}<p>{offer.notice.text}</p>{/if}
    </article>
  {/if}
{/snippet}

{#snippet table()}
  {#if offer?.table}<Guard fresh={view}><CompareTable table={offer.table} {focus} /></Guard>{/if}
{/snippet}

{#snippet held()}
  {#if offer?.held}<Guard fresh={view}><article class="card held"><HeldRow held={offer.held} size={34} /></article></Guard>{/if}
{/snippet}

{#snippet column(at: Column, first: boolean)}
  <aside
    style:transform="translate({at.x}px, {at.y}px) scale({zoom})"
    style:width="{at.width / zoom}px"
    {@attach fitted(at.room / zoom, view, focus, single)}
  >
    {#if first}
      {@render message(view.offline)}
      {#if effect}<Guard fresh={view}><EffectCard {effect} /></Guard>{/if}
    {/if}
    {#if single || first === (effect === null)}{@render table()}{/if}
    {#if first && why}<Guard fresh={view}><WhyPanel {why} /></Guard>{/if}
    {#if single || !first}{@render held()}{/if}
  </aside>
{/snippet}

{#each view.cards as card, index (index)}
  {@const badge = view.badges.find((one) => one.card.left === card.left)}
  {#if badge?.id}
    <div
      class="target"
      style:transform="translate({card.left}px, {card.top}px)"
      style:width="{card.right - card.left}px"
      style:height="{card.bottom - card.top}px"
      {@attach hoverable(`pick:${badge.id}`)}
    ></div>
  {/if}
{/each}
{#each view.badges as badge, index (index)}
  <Guard fresh={view}><Badge {badge} {height} detailed={bare && !arena} /></Guard>
{/each}

{#if bare}
  <div class="above">{@render message(view.offline)}</div>
{:else}
  {#if sides.left}{@render column(sides.left, true)}{/if}
  {#if sides.right}{@render column(sides.right, sides.left === null)}{/if}
{/if}

<style>
  .target,
  aside {
    position: absolute;
    top: 0;
    left: 0;
  }
  .target {
    pointer-events: none;
  }
  aside {
    display: grid;
    gap: 12px;
    justify-items: stretch;
    transform-origin: 0 0;
  }
  /* Over the badges, where the game draws nothing. */
  .above {
    position: absolute;
    top: 12px;
    left: 50%;
    display: flex;
    gap: 12px;
    transform: translateX(-50%);
  }
  .above .notice {
    padding: 10px 22px 12px;
  }
  .above p {
    margin-top: 2px;
  }
  .notice .name {
    font-size: 21px;
  }
  .notice p {
    margin-top: 7px;
  }
  .held {
    padding: 16px 20px;
  }
</style>
