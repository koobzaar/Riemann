<script lang="ts">
  import type { BadgeView, DesignPoint, DesignRect } from "../lib/types";
  import type { Stage } from "./layout";
  import { contains } from "./regions.svelte";
  import Badge from "./Badge.svelte";
  import MiniIcon from "./MiniIcon.svelte";

  let { cards, badges, cursor, strings, stage, panel }: {
    cards: DesignRect[];
    badges: BadgeView[];
    cursor: DesignPoint | null;
    strings: Record<string,string>;
    stage: Stage;
    panel: DesignRect | null;
  } = $props();

  const hovered = $derived(badges.find(b => cursor && contains(b.card, cursor)));
  const focus = $derived(hovered ?? badges.find(b => b.first));
  const top = $derived(Math.min(...cards.map(c => c.top)));
  const left = $derived(Math.min(...cards.map(c => c.left)));
  const right = $derived(Math.max(...cards.map(c => c.right)));
  const width = $derived(Math.min(330, left - 48, stage.width - right - 48));
  const pivot = $derived(focus?.evidence.item && !focus.why[0]?.text.includes(focus.evidence.item[0]) ? focus.evidence.item : null);
  const peak = $derived(Math.max(...badges.map(b => Math.abs(b.evidence.power?.[0] ?? 0))));
  const leftBlocked = $derived(panel !== null && panel.left < left && panel.top < top + 240 && panel.bottom > top);
  const rightBlocked = $derived(panel !== null && panel.right > right && panel.top < top + 340 && panel.bottom > top);

  function intervalBar(bounds: [number, number]) {
    const [lo, hi] = bounds;
    const clamp = (v: number) => Math.max(0, Math.min(100, (v + 4) * 10));
    const start = clamp(lo);
    const end = clamp(hi);
    const tone = lo > 0 ? "positive" : hi < 0 ? "negative" : "neutral";
    return { left: start, width: Math.max(4, end - start), tone };
  }
</script>

{#each badges as badge (badge.card.left)}
  <Badge {badge} {strings} />
{/each}
{#if focus && width >= 200}
  {@const e = focus.evidence}
  <div class="sides" style:top="{top}px" style:--size="{width}px" style:--room="{stage.height-top-12}px">
    {#key focus.name}
      {#if !leftBlocked && (pivot || e.margin)}
        <aside style:right="{stage.width-left+20}px">
          {#if pivot}
            <small>{strings["graph.suggest"]}</small>
            <div class="item"><MiniIcon url={pivot[1]} letter={pivot[0]} size={44} />{pivot[0]}</div>
          {/if}
          {#if e.margin}
            {#if pivot}<hr />{/if}
            <b class:tied={focus.close_call}>{strings["graph.compare"]}</b>
            <p>{e.margin}</p>
          {/if}
        </aside>
      {/if}
      {#if hovered && !rightBlocked && (e.games || e.standing || e.power || e.synergies?.length || e.synergy_summary || focus.why.length > 1)}
        <aside style:left="{right+20}px">
          {#if e.standing}<small>{e.standing}</small>{/if}
          {#if e.games}<div class="sample">{e.games}</div>{/if}
          {#if e.interval_bounds}
            {@const bar = intervalBar(e.interval_bounds)}
            <div class="interval {bar.tone}">
              <i style:left="{bar.left}%" style:width="{bar.width}%"></i>
            </div>
          {/if}
          {#if e.interval}<p>{e.interval}</p>{/if}
          {#if e.chance}<p>{e.chance}</p>{/if}
          {#if e.synergies?.length || e.synergy_summary}
            <hr />
            <b>{strings["graph.synergies"]}</b>
            {#if e.synergy_summary}<small class="sub">{e.synergy_summary}</small>{/if}
            {#each e.synergies ?? [] as syn, i (i)}
              <div class="syn">
                {#if syn.icon_url || syn.letter}<MiniIcon url={syn.icon_url} letter={syn.letter} size={20} />{/if}
                <span class="fit">{syn.text}</span>
                <b class="tone-{syn.tone}">{syn.value}</b>
              </div>
            {/each}
          {/if}
          {#if peak && e.power}
            <hr />
            <b>{strings["graph.damage"]}</b>
            {#each badges as other (other.card.left)}
              {#if other.evidence.power}
                {@const [value, text] = other.evidence.power}
                <div class="bar" class:active={other === focus}>
                  <span class="fit">{other.name}</span>
                  <span class="track"><i class:loss={value < 0} style:width="{100*Math.abs(value)/peak}%"></i></span>
                  <b>{text}</b>
                </div>
              {/if}
            {/each}
            {#each e.power_breakdown ?? [] as p, i (i)}
              <div class="syn power-row">
                {#if p.icon_url || p.letter}<MiniIcon url={p.icon_url} letter={p.letter} size={18} />{/if}
                <span class="fit">{p.text}</span>
                <b class="tone-{p.tone}">{p.value}</b>
              </div>
            {/each}
          {/if}
          {#if !e.synergies?.length}
            {#each focus.why.slice(1) as line, i (i)}
              {#if (!e.item || !line.text.includes(e.item[0])) && !(focus.trap && line.value === focus.stats?.[0])}
                <p>{line.text} <b class="tone-{line.tone}">{line.value}</b></p>
              {/if}
            {/each}
          {/if}
        </aside>
      {/if}
    {/key}
  </div>
{/if}

<style>
  .sides { position: absolute; left: 0; right: 0; pointer-events: none; }
  aside {
    position: absolute;
    width: var(--size);
    max-height: var(--room);
    overflow: hidden;
    box-sizing: border-box;
    padding: 20px;
    border-radius: 17px;
    background: var(--panel-bg);
    color: var(--panel-text);
    font-size: 17px;
    animation: enter .18s ease-out;
  }
  small, p { color: var(--muted); font-size: 16px; }
  p { margin: 9px 0 0; }
  .sample, .item {
    display: flex;
    align-items: center;
    gap: 10px;
    font: 24px/1.14 Georgia, serif;
    margin-top: 9px;
    letter-spacing: -.6px;
  }
  hr { border: none; border-top: 1px solid var(--hairline); margin: 18px 0; }
  .tied { color: var(--tear-text); }
  .interval {
    position: relative;
    height: 7px;
    margin-top: 12px;
    border-radius: 5px;
    background: var(--hairline);
  }
  .interval::after {
    content: "";
    position: absolute;
    left: 40%;
    top: -3px;
    height: 13px;
    border-left: 1px solid var(--silver);
  }
  .interval i {
    position: absolute;
    height: 100%;
    border-radius: 5px;
    background: var(--silver);
    animation: grow .25s ease-out;
  }
  .interval.positive i { background: var(--teal); }
  .interval.negative i { background: var(--down); }
  .bar { display: grid; grid-template-columns: 1fr 25% 52px; gap: 6px; align-items: center; margin-top: 12px; font-size: 15px; }
  .bar b { text-align: right; }
  .track, i { display: block; height: 7px; border-radius: 5px; background: var(--hairline); }
  i { background: var(--silver); transform-origin: left; animation: grow .25s ease-out; }
  .active { font-weight: 700; }
  .active i { background: var(--gold); }
  .bar .loss { background: var(--down); }
  .sub { display: block; margin-top: 4px; font-size: 14px; }
  .syn { display: flex; align-items: center; gap: 7px; margin-top: 8px; font-size: 14px; }
  .syn span { flex: 1; min-width: 0; }
  .syn b { white-space: nowrap; }
  .power-row { color: var(--muted); font-size: 13px; }
  @keyframes enter { from { opacity: 0; transform: translateY(4px); } }
  @keyframes grow { from { transform: scaleX(0); } }
</style>
