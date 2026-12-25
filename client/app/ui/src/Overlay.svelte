<script lang="ts">
  import { flushSync, onMount } from "svelte";
  import "./lib/theme.css";
  import "./overlay/stage.css";
  import { alive as answer, on, ready, send, snapshot, type Cursor } from "./lib/bridge";
  import type { Info, Layout, View } from "./lib/types";
  import { contains, DEFAULT_LAYOUT, stageOf } from "./overlay/layout";
  import { measured, remeasure, setPaused, setScale, stopMeasuring } from "./overlay/regions.svelte";
  import Stage from "./overlay/Stage.svelte";
  import { animated } from "./overlay/transition";

  let view = $state.raw<View | null>(null);
  let info = $state.raw<Info | null>(null);
  let cursor = $state.raw<Cursor>(null);
  let dragging = $state(false);
  /** What the player made of the layout, until Rust's `info` says what is saved. */
  let held = $state.raw<Layout | null>(null);
  let innerWidth = $state(1920);
  let innerHeight = $state(1080);
  let root = $state<HTMLElement>();
  /** The newest view: one that arrives while the panel opens is drawn when it has opened. */
  let latest: View | null = null;

  const stage = $derived(stageOf(innerWidth, innerHeight));
  const layout = $derived(held ?? info?.layout ?? DEFAULT_LAYOUT);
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

  function place(part: Partial<Layout>) {
    dragging = true;
    held = { ...layout, ...part };
  }

  function drop(keep: boolean) {
    dragging = false;
    if (keep) save(layout);
    else held = null;
  }

  function save(next: Layout) {
    // Rust publishes no `info` for a layout already saved, so this one is kept as is.
    held = next;
    send({ kind: "layout", ...next }).then((refused) => {
      if (refused === null) return;
      console.error(refused);
      if (!dragging) held = null;
    });
  }

  onMount(() => {
    ready().catch((error: unknown) => console.error("ready", error));
    let alive = true;
    const listening = [
      on("view", show),
      on("info", (next) => {
        info = next;
        if (!dragging) held = null;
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
      {layout}
      {hovered}
      theme={info?.theme ?? "dark"}
      onplace={place}
      ondrop={drop}
      onfold={() => save({ ...layout, details_open: !layout.details_open })}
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
