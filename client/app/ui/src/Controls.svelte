<script lang="ts">
  import { onMount } from "svelte";
  import "./lib/theme.css";
  import { augments, fit, on, send, snapshot, strings as loadStrings, type Strings } from "./lib/bridge";
  import type { Controls, Info, Ocr } from "./lib/types";
  import Window from "./controls/Window.svelte";

  let controls = $state.raw<Controls | null>(null);
  let info = $state.raw<Info | null>(null);
  let ocr = $state.raw<Ocr | null>(null);
  let strings = $state.raw<Strings | null>(null);
  let choices = $state.raw<ReadonlyMap<string, string>>(new Map());
  const locale = $derived(info?.locale);
  const theme = $derived(info?.theme);
  /** A field to name an augment in can be on the page. */
  const naming = $derived(controls && (controls.room || controls.cards.length > 0) ? controls.mode : null);

  onMount(() => {
    let alive = true;
    const listening = [
      on("controls", (next) => (controls = next)),
      on("info", (next) => (info = next)),
      on("ocr", (next) => (ocr = next)),
    ];
    Promise.all(listening)
      .then(snapshot)
      .then((latest) => {
        if (!alive) return;
        controls ??= latest.controls;
        info ??= latest.info;
        ocr ??= latest.ocr;
      })
      .catch((error: unknown) => console.error("snapshot", error));
    return () => {
      alive = false;
      for (const pending of listening) pending.then((stop) => stop()).catch((error: unknown) => console.error(error));
    };
  });

  /** Asks Rust, and keeps the answer unless another question came meanwhile. */
  function ask<T>(what: string, question: () => Promise<T>, keep: (answer: T) => void) {
    let current = true;
    question()
      .then((answer) => current && keep(answer))
      .catch((error: unknown) => console.error(what, error));
    return () => {
      current = false;
    };
  }

  $effect(() => {
    if (!locale) return;
    document.documentElement.lang = locale.replace("_", "-");
    return ask("strings", loadStrings, (table) => (strings = table));
  });
  $effect(() => {
    void locale;
    if (!naming) return;
    return ask("augments", augments, (all) => (choices = new Map(all.map(([id, name]) => [name, id]))));
  });
  $effect(() => {
    if (theme) document.documentElement.dataset.theme = theme;
  });

  /** The window is as tall as the page. */
  function fitted(page: HTMLElement) {
    const watch = new ResizeObserver(() => {
      fit(page.offsetHeight * devicePixelRatio).catch((error: unknown) => console.error("fit", error));
    });
    watch.observe(page);
    return () => watch.disconnect();
  }
</script>

{#if controls && info && strings}
  <main {@attach fitted}><Window {controls} {info} {ocr} {strings} {choices} {send} /></main>
{/if}

<style>
  :global(html) {
    background: var(--panel);
    /* A bar that shows while the window grows would move everything. */
    scrollbar-width: none;
  }
  :global(html[data-theme="dark"]) {
    color-scheme: dark;
  }
  :global(body) {
    margin: 0;
  }
  main {
    padding: 22px 24px 18px;
  }
  main :global(:focus-visible) {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
</style>
