<script lang="ts">
  import { send } from "../lib/bridge";
  import type { DesignPoint, Offline, PanelView } from "../lib/types";
  import { fitted } from "./fit";
  import Handle from "./Handle.svelte";
  import { PANEL_WIDTH } from "./layout";
  import PickerBody from "./PickerBody.svelte";
  import { clickable } from "./regions.svelte";
  import TrackBody from "./TrackBody.svelte";

  let {
    panel,
    offline,
    focus,
    at,
    scale,
    room,
    onmove,
    ondrop,
    height = $bindable(0),
  }: {
    panel: PanelView;
    offline: Offline | null;
    focus: string | null;
    at: DesignPoint;
    scale: number;
    room: number;
    onmove: (to: DesignPoint) => void;
    ondrop: (keep: boolean) => void;
    height?: number;
  } = $props();

  function switchBuild() {
    send({ kind: "switch_build" }).then((refused) => refused && console.error(refused));
  }
</script>

<section
  class="panel"
  style:width="{PANEL_WIDTH}px"
  style:transform="translate({at.x}px, {at.y}px)"
  bind:offsetHeight={height}
  {@attach fitted(room, panel, offline)}
>
  <div class="top">
    <Handle look="tab" open {at} {scale} {onmove} {ondrop}>
      {#if offline}<i class="signal"></i>{/if}
      <span class="fit">{offline?.title ?? panel.title}</span>
      <svg viewBox="0 0 11 7" aria-hidden="true"><path d="M1 1l4.5 4.5L10 1" /></svg>
    </Handle>
    {#if panel.switch_build}
      <button class="switch" onclick={switchBuild} {@attach clickable}>{panel.switch_build}</button>
    {/if}
  </div>
  <div class="body">
    <div class:stale={offline !== null}>
      {#if panel.body.layout === "track"}
        <TrackBody track={panel.body} {focus} />
      {:else if panel.body.layout === "picker"}
        <PickerBody picker={panel.body} />
      {:else if panel.body.layout === "empty"}
        <p>{panel.body.text}</p>
      {/if}
    </div>
    {#if offline}
      <div class="rule"></div>
      <p class="muted">{offline.text}</p>
    {/if}
  </div>
</section>

<style>
  .panel {
    position: absolute;
    top: 0;
    left: 0;
    filter: drop-shadow(var(--shade));
    view-transition-name: panel;
  }
  .top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 26px;
  }
  .top :global(.tab) {
    position: relative;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    margin-bottom: -1px;
    border-radius: 17px 17px 0 0;
    padding: 0 15px 0 20px;
    background: var(--panel);
    font-size: 14.5px;
    font-weight: 600;
  }
  /* The curve that joins the tab to the panel under it. */
  .top :global(.tab)::after {
    content: "";
    position: absolute;
    bottom: 0;
    left: calc(100% - 0.5px);
    width: 18px;
    height: 18px;
    background: radial-gradient(circle at 100% 0, transparent 17.6px, var(--panel) 18.1px);
  }
  svg {
    flex: none;
    width: 11px;
    height: 7px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .signal {
    flex: none;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--down);
  }
  .switch {
    flex: none;
    height: 28px;
    margin-top: 2px;
    border-radius: 14px;
    padding: 0 13px;
    background: var(--panel);
    font-size: 13.5px;
    font-weight: 600;
  }
  .switch:hover {
    background: var(--best);
    color: var(--on-best);
  }
  .body {
    border-radius: 0 24px 24px 24px;
    padding: 18px 20px 20px;
    background: var(--panel);
  }
  .stale {
    opacity: 0.5;
  }
</style>
