<script lang="ts">
  import { drag, send } from "../lib/bridge";
  import type { DesignPoint, PanelView } from "../lib/types";
  import ArenaBody from "./ArenaBody.svelte";
  import Eyebrow from "./Eyebrow.svelte";
  import Footer from "./Footer.svelte";
  import Picker from "./Picker.svelte";
  import { clickable, remeasure } from "./regions.svelte";
  import Tile from "./Tile.svelte";
  import TrackBody from "./TrackBody.svelte";

  // `onmove` gets the bar's wanted spot during a drag; `ondrop(true)` keeps where it is, `ondrop(false)` goes back.
  let {
    panel,
    strings = {},
    at,
    scale,
    onmove,
    ondrop,
    body = $bindable(0),
  }: {
    panel: PanelView;
    strings?: Record<string,string>;
    at: DesignPoint;
    scale: number;
    onmove: (to: DesignPoint) => void;
    ondrop: (moved: boolean) => void;
    /** The rendered height under the bar, in design px. */
    body?: number;
  } = $props();

  /** Design pixels the pointer travels before a press becomes a drag: a quick click slides a little. */
  const DRAG_START = 12;
  let pressed: { id: number; x: number; y: number; from: DesignPoint; moved: boolean } | null = null;

  function down(event: PointerEvent) {
    if (event.button !== 0 || pressed !== null || !(event.currentTarget instanceof HTMLElement)) return;
    pressed = { id: event.pointerId, x: event.clientX, y: event.clientY, from: at, moved: false };
    event.currentTarget.setPointerCapture(event.pointerId);
    drag(true).catch((error: unknown) => console.error("drag", error));
  }

  function follow(event: PointerEvent) {
    if (pressed === null) return;
    const dx = event.clientX - pressed.x;
    const dy = event.clientY - pressed.y;
    if (!pressed.moved && Math.max(Math.abs(dx), Math.abs(dy)) < DRAG_START * scale) return;
    pressed.moved = true;
    onmove({ x: pressed.from.x + dx / scale, y: pressed.from.y + dy / scale });
  }

  /** Ends the press: a drag lands where it is (`commit`) or goes back; a click folds the panel. */
  function release(commit: boolean) {
    if (pressed === null) return;
    const moved = pressed.moved;
    pressed = null;
    drag(false).catch((error: unknown) => console.error("drag", error));
    if (moved) {
      ondrop(commit);
    } else if (commit) {
      send({ kind: "toggle_panel" }).then((refused) => refused && console.error(refused));
    }
  }

  const ours = (event: PointerEvent) => pressed !== null && event.pointerId === pressed.id;

  function move(event: PointerEvent) {
    if (!ours(event)) return;
    follow(event);
    // A release outside the window may never reach the page: the next move shows it.
    if ((event.buttons & 1) === 0) release(true);
  }

  function up(event: PointerEvent) {
    if (!ours(event)) return;
    follow(event);
    release(true);
  }

  function lost(event: PointerEvent) {
    if (ours(event)) release((event.buttons & 1) === 0);
  }

  // Unmounted mid-drag (the panel hid): Rust must not keep holding the mouse.
  $effect(() => () => release(false));

  function switchBuild() {
    send({ kind: "switch_build" }).then((refused) => refused && console.error(refused));
  }
</script>

<div class="anchor" style:transform="translate({at.x}px, {at.y}px)" bind:offsetHeight={body}>
  <div class="bar">
    <button
      class="toggle"
      onpointerdown={down}
      onpointermove={move}
      onpointerup={up}
      onpointercancel={() => release(false)}
      onlostpointercapture={lost}
      aria-expanded={!panel.minimized}
      {@attach clickable}
    >
      {#if panel.preview}
        <Tile tile={panel.preview} size={20} hover={false} /><span class="fit">{panel.preview.name}</span>
      {:else}{panel.bar}{/if}<span class="arrow">{panel.minimized ? "▸" : "▾"}</span>
    </button>
    {#if panel.switch_build}
      <button class="switch" onclick={switchBuild} {@attach clickable}>{panel.switch_build}</button>
    {/if}
    {#if panel.offline}<span class="offline">{panel.offline}</span>{/if}
  </div>
  {#if panel.body}
    {@const body = panel.body}
    <section class="panel" onanimationend={remeasure}>
      {#if body.layout === "track"}
        <TrackBody track={body} {strings} />
      {:else if body.layout === "picker"}
        <Picker {strings} required={body.required} heading={body.heading} hint={body.hint} builds={body.builds} footer={body.footer} />
      {:else if body.layout === "core_complete"}
        <Eyebrow label={body.heading} tone="gold" count={body.count} />
        {#each body.choices as [tile, reason], index (index)}
          <div class="line">
            <Tile {tile} size={28} />
            <span class="said">
              <b class="fit">{tile.name}</b>
              <span class="reason fit">{reason}</span>
            </span>
          </div>
        {/each}
        {#if body.footer}<div class="after"><Footer footer={body.footer} /></div>{/if}
      {:else if body.layout === "arena"}
        <ArenaBody arena={body} />
      {:else if body.layout === "footer"}
        <Footer footer={body} />
      {:else}
        <p class="empty">{body.text}</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  .anchor {
    position: absolute;
    top: 0;
    left: 0;
    width: 342px;
  }
  .bar {
    position: absolute;
    bottom: 100%;
    display: flex;
    max-width: 100%;
    height: 24px;
  }
  button {
    border: none;
    white-space: nowrap;
    font: inherit;
    font-size: 12px;
    font-weight: 700;
    cursor: pointer;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 342px;
    border-radius: 9px 9px 0 0;
    min-width: 130px;
    padding: 0 8px;
    background: var(--panel-bg);
    color: var(--gold);
    text-align: left;
    touch-action: none;
  }
  .toggle[aria-expanded="false"] {
    border-radius: 9px;
    height: 24px;
    align-self: end;
  }
  .toggle:hover {
    color: var(--panel-text);
  }
  .arrow {
    margin-left: auto;
  }
  .switch,
  .offline {
    flex: none;
  }
  .switch {
    border-radius: 9px 9px 0 0;
    margin-left: 2px;
    padding: 0 8px;
    background: var(--card-fill);
    color: var(--gold);
    font-size: 11px;
  }
  .switch:hover {
    color: var(--gold-hi);
  }
  .offline {
    display: flex;
    align-items: center;
    align-self: center;
    gap: 6px;
    height: 20px;
    margin-left: 4px;
    border-radius: 10px;
    padding: 0 8px;
    background: var(--panel-bg);
    color: var(--muted);
    white-space: nowrap;
    font-size: 11px;
  }
  .offline::before {
    content: "";
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--down);
  }
  .panel {
    box-sizing: border-box;
    padding: 16px;
    border: 1px solid var(--panel-edge);
    border-radius: 0 16px 16px 16px;
    background: var(--panel-bg);
    color: var(--panel-text);
    animation: rise 0.18s ease-out;
  }
  .line {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-top: 14px;
  }
  .said {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .said b {
    font-size: 14px;
  }
  .reason {
    color: var(--muted);
    font-size: 11px;
  }
  .after {
    margin-top: 16px;
  }
  .empty {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
  }
</style>
