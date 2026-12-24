<script lang="ts">
  import { flushSync, onMount } from "svelte";
  import "./lib/theme.css";
  import "./overlay/stage.css";
  import { alive as answer, on, ready, send, snapshot, type Cursor } from "./lib/bridge";
  import type { DesignPoint, Info, View } from "./lib/types";
  import { contains, DEFAULT_BAR, stageOf } from "./overlay/layout";
  import { measured, remeasure, setPaused, setScale, stopMeasuring } from "./overlay/regions.svelte";
  import Stage from "./overlay/Stage.svelte";
  import { animated } from "./overlay/transition";

  let view = $state.raw<View | null>(null);
  let info = $state.raw<Info | null>(null);
  let cursor = $state.raw<Cursor>(null);
  let dragging = $state(false);
  /** Where the player dropped the strip, until Rust's `info` says where it is saved. */
  let bar = $state.raw<DesignPoint | null>(null);
  let innerWidth = $state(1920);
  let innerHeight = $state(1080);
  let root = $state<HTMLElement>();
  /** The newest view: one that arrives while the panel opens is drawn when it has opened. */
  let latest: View | null = null;

  const stage = $derived(stageOf(innerWidth, innerHeight));
  const shown = $derived(bar ?? info?.bar ?? DEFAULT_BAR);
  const hovered = $derived.by(() => {
    const point = cursor;
    if (point === null || dragging) return null;
    return measured.hovers.find(({ rect }) => contains(rect, point))?.info ?? null;
  });

  function show(next: View) {
    latest = next;
    const draw = () => flushSync(() => (view = latest));
    if (dragging || view === null || !animated(view, next)) {
      view = next;
      return;
    }
    // A transition the browser skips (a hidden window, another one that starts) still draws.
    document.startViewTransition(draw).ready.catch((skipped: unknown) => console.debug("transition", skipped));
  }

  function move(to: DesignPoint) {
    dragging = true;
    bar = to;
  }

  function drop(keep: boolean) {
    dragging = false;
    // Rust publishes no `info` for a spot already saved, so the dropped one is kept as is.
    if (!keep || bar === null) {
      bar = null;
      return;
    }
    send({ kind: "bar", ...bar }).then((refused) => {
      if (refused === null) return;
      console.error(refused);
      if (!dragging) bar = null;
    });
  }

  onMount(() => {
    ready().catch((error: unknown) => console.error("ready", error));
    let alive = true;
    const listening = [
      on("view", show),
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
      .then((first) => {
        if (!alive) return;
        view ??= first.view;
        info ??= first.info;
      })
      .catch((error: unknown) => console.error("snapshot", error));
    const changes = new MutationObserver(remeasure);
    if (root) changes.observe(root, { subtree: true, childList: true, attributes: true, characterData: true });
    return () => {
      alive = false;
      changes.disconnect();
      stopMeasuring();
      for (const pending of listening) pending.then((stop) => stop()).catch((error: unknown) => console.error(error));
    };
  });

  $effect(() => {
    if (info) document.documentElement.lang = info.locale.replace("_", "-");
  });
  $effect(() => setScale(stage.scale));
  $effect(() => setPaused(dragging));
</script>

<svelte:window bind:innerWidth bind:innerHeight />

<div bind:this={root}>
  {#if view}
    <Stage
      {view}
      {stage}
      bar={shown}
      {hovered}
      theme={info?.theme ?? "dark"}
      onmove={move}
      ondrop={drop}
    />
  {/if}
</div>

<style>
  :global(html, body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
    user-select: none;
  }
</style>
