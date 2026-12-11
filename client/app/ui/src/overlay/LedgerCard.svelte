<script module lang="ts">
  import type { Tone } from "../lib/types";

  /** Tones that colour a line's words; any other leaves them plain. */
  const COLOURED: ReadonlySet<Tone> = new Set(["muted", "zero", "tie"]);
</script>

<script lang="ts">
  import { t, type Strings } from "../lib/bridge";
  import type { DesignRect } from "../lib/types";
  import { fitLedger, LEDGER, placeLedger, type Stage } from "./layout";
  import MiniIcon from "./MiniIcon.svelte";
  import type { HoverInfo } from "./regions.svelte";

  let {
    info,
    piece,
    panel,
    stage,
    strings,
  }: { info: HoverInfo; piece: DesignRect; panel: DesignRect; stage: Stage; strings: Strings } = $props();

  const fitted = $derived(fitLedger(info.titled[1].sections, stage.height));
  const at = $derived(placeLedger(panel, piece, fitted.height, stage));
  const score = $derived(info.titled[1].score);
</script>

<aside
  style:left="{at.x}px"
  style:top="{at.y}px"
  style:width="{LEDGER.width}px"
  style:padding="{LEDGER.pad}px"
>
  <header style:height="{LEDGER.title}px">
    <MiniIcon url={info.icon} letter={info.letter} size={26} />
    <span class="name fit">{info.titled[0]}</span>
    {#if score}<span class="score">{score}</span>{/if}
  </header>
  {#each fitted.sections as section, index (index)}
    <div class="head" style:height="{LEDGER.head}px">
      <span class="fit">{section.title}</span>
      {#if section.total}<b>{section.total}</b>{/if}
    </div>
    {#each section.lines as line, at (at)}
      <div class="line" style:height="{LEDGER.line}px">
        {#if line.icon_url || line.letter}<MiniIcon url={line.icon_url} letter={line.letter} size={16} />{/if}
        <span class="fit tone-{COLOURED.has(line.tone) || line.code ? line.tone : 'plain'}">
          {line.text}{#if line.code}<span class="code">[{line.code}]</span>{/if}
        </span>
        {#if line.value}<b class="tone-{line.tone}">{line.value}</b>{/if}
      </div>
    {/each}
  {/each}
  {#if fitted.hidden > 0}
    <div class="line more" style:height="{LEDGER.line}px">
      {t(strings, "ui.more", { count: String(fitted.hidden) })}
    </div>
  {/if}
</aside>

<style>
  aside {
    position: absolute;
    box-sizing: border-box;
    border: 1px solid var(--gold);
    border-radius: 12px;
    background: var(--panel-bg);
    color: var(--panel-text);
    pointer-events: none;
  }
  header {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .name {
    flex: 1;
    color: var(--gold-hi);
    font-size: 15px;
    font-weight: 700;
    line-height: 26px;
  }
  .score {
    font-size: 18px;
    font-weight: 700;
    line-height: 26px;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    color: var(--muted);
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
  }
  .head b {
    flex: none;
    color: var(--panel-text);
  }
  .line {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
  }
  .line .fit {
    flex: 1;
  }
  .line b {
    flex: none;
  }
  .code {
    margin-left: 0.5em;
  }
  .more {
    color: var(--muted);
  }
</style>
