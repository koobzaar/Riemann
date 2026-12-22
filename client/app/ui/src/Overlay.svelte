<script lang="ts">
  import { onMount } from "svelte";
  import { alive as answer, on, ready, send, snapshot, strings as loadStrings, type Cursor, type Strings } from "./lib/bridge";
  import type { DesignPoint, Info, View } from "./lib/types";
  import Offers from "./overlay/Offers.svelte";
  import { besideOffer, clampBar, DEFAULT_BAR, DESIGN_WIDTH, PANEL_ROOM, PANEL_WIDTH } from "./overlay/layout";
  import LedgerCard from "./overlay/LedgerCard.svelte";
  import Panel from "./overlay/Panel.svelte";
  import { contains, measured, remeasure, setPaused, setScale, stopMeasuring } from "./overlay/regions.svelte";

  let view = $state<View | null>(null);
  let info = $state<Info | null>(null);
  let cursor = $state<Cursor>(null);
  let strings = $state<Strings>({});
  let dragging = $state(false);
  /** Where the player dropped the bar, until Rust's `info` says where it is saved. */
  let bar = $state<DesignPoint | null>(null);
  let innerWidth = $state(DESIGN_WIDTH);
  let innerHeight = $state(1080);
  let panelElement = $state<HTMLElement>();
  /** The panel's rendered height under the bar: a tall picker moves the bar up to fit. */
  let body = $state(0);

  const scale = $derived(innerWidth > 0 ? innerWidth / DESIGN_WIDTH : 1);
  const stage = $derived({ width: DESIGN_WIDTH, height: innerHeight / scale });
  const saved = $derived(clampBar(bar ?? info?.bar ?? DEFAULT_BAR, stage.height, body));
  const at = $derived(dragging || !view?.panel ? saved :
    besideOffer(saved, view.cards, view.panel.minimized));
  const panelRect = $derived({
    left: at.x,
    top: at.y,
    right: at.x + PANEL_WIDTH,
    bottom: at.y + Math.max(PANEL_ROOM, body),
  });
  const locale = $derived(info?.locale ?? null);

  const hovered = $derived.by(() => {
    const point = cursor;
    if (point === null || dragging || !view?.panel?.body) return null;
    return measured.hovers.find(({ rect, info }) => info !== "card" && contains(rect, point)) ?? null;
  });

  function move(to: DesignPoint) {
    dragging = true;
    bar = clampBar(to, stage.height, body);
  }

  function drop(keep: boolean) {
    dragging = false;
    // Rust publishes no `info` for a spot already saved, so the dropped one is kept as is.
    if (!keep) {
      bar = null;
      return;
    }
    // Where it was dropped, not where an offer pushes it for now.
    send({ kind: "bar", x: saved.x, y: saved.y }).then((refused) => {
      if (refused === null) return;
      console.error(refused);
      if (!dragging) bar = null;
    });
  }

  onMount(() => {
    ready().catch((error: unknown) => console.error("ready", error));
    let alive = true;
    const listening = [
      on("view", (next) => (view = next)),
      on("info", (next) => {
        info = next;
        if (!dragging) bar = null;
      }),
      on("cursor", (next) => (cursor = next)),
      on("pulse", () => answer().catch((error: unknown) => console.error("alive", error))),
    ];
    // Listening first: what was emitted before the page loaded comes from the snapshot, and
    // nothing newer is overwritten by it.
    Promise.all(listening)
      .then(snapshot)
      .then((latest) => {
        if (!alive) return;
        view ??= latest.view;
        info ??= latest.info;
      })
      .catch((error: unknown) => console.error("snapshot", error));
    // Observe the interactive panel and the passive card targets together.
    const changes = new MutationObserver(remeasure);
    if (panelElement) {
      changes.observe(panelElement, { subtree: true, childList: true, attributes: true, characterData: true });
    }
    return () => {
      alive = false;
      changes.disconnect();
      stopMeasuring();
      for (const pending of listening) pending.then((stop) => stop()).catch((error: unknown) => console.error(error));
    };
  });

  $effect(() => {
    void locale;
    let current = true;
    loadStrings()
      .then((table) => {
        if (current) strings = table;
      })
      .catch((error: unknown) => console.error("strings", error));
    return () => {
      current = false;
    };
  });

  $effect(() => setScale(scale));
  $effect(() => setPaused(dragging));
</script>

<svelte:window bind:innerWidth bind:innerHeight />

<div class="stage" style:transform="scale({scale})" style:height="{stage.height}px">
  <div bind:this={panelElement}>
    {#if view?.badges.length}
      <Offers cards={view.cards} badges={view.badges} {cursor} {stage} {strings} panel={view.panel?.body ? panelRect : null} />
    {/if}
    {#if view?.panel}
      <Panel {strings} panel={view.panel} {at} {scale} onmove={move} ondrop={drop} bind:body />
    {/if}
  </div>
  {#if hovered && hovered.info !== "card"}
    <LedgerCard info={hovered.info} piece={hovered.rect} panel={panelRect} {stage} {strings} />
  {/if}
</div>

<style>
  :global(html, body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    user-select: none;
  }
  .stage {
    position: absolute;
    top: 0;
    left: 0;
    width: 1920px;
    transform-origin: 0 0;
  }
</style>
