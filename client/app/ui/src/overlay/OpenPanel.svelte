<script lang="ts">
  import { send } from "../lib/bridge";
  import type { DesignPoint, Offline, PanelView } from "../lib/types";
  import Block from "./Block.svelte";
  import { fitted } from "./fit";
  import Grip from "./Grip.svelte";
  import { PANEL_WIDTH, type Stage, wholeRoom } from "./layout";
  import PickerBody from "./PickerBody.svelte";
  import { clickable } from "./regions.svelte";
  import Tab from "./Tab.svelte";
  import TrackBody from "./TrackBody.svelte";

  let {
    panel,
    offline,
    focus,
    at,
    zoom,
    stage,
    size,
    onmove,
    onsize,
    ondrop,
    height = $bindable(0),
  }: {
    panel: PanelView;
    offline: Offline | null;
    focus: string | null;
    at: DesignPoint;
    zoom: number;
    stage: Stage;
    size: number;
    onmove: (to: DesignPoint) => void;
    onsize: (size: number) => void;
    ondrop: (keep: boolean) => void;
    height?: number;
  } = $props();

  function ask(kind: "toggle_panel" | "switch_build") {
    send({ kind }).then((refused) => refused && console.error(refused));
  }
</script>

<Block
  look="panel"
  {at}
  {zoom}
  width={PANEL_WIDTH}
  scale={stage.scale}
  {onmove}
  {ondrop}
  bind:height
  {@attach fitted(wholeRoom(stage) / zoom, panel, offline)}
>
  <div class="top">
    <Tab open onclick={() => ask("toggle_panel")}>
      {#if offline}<i class="signal"></i>{/if}
      <span class="fit">{offline?.title ?? panel.title}</span>
    </Tab>
    {#if panel.switch_build}
      <button class="switch" onclick={() => ask("switch_build")} {@attach clickable}>{panel.switch_build}</button>
    {/if}
  </div>
  <div class="body" {@attach clickable}>
    <div class="answer">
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
    <Grip {size} width={PANEL_WIDTH * zoom} height={height * zoom} scale={stage.scale} {onsize} {ondrop} />
  </div>
</Block>

<style>
  :global(.block.panel) {
    filter: drop-shadow(var(--shade));
    view-transition-name: panel;
  }
  .top {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 26px;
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
    position: relative;
    border-radius: 0 24px 24px 24px;
    padding: 18px 20px 20px;
    background: var(--panel);
  }
</style>
