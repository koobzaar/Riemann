<script lang="ts">
  import type { Against } from "../lib/types";
  import Piece from "./Piece.svelte";

  let { against, alone }: { against: Against; /** No other card says what the column is about. */ alone: boolean } = $props();
  const titled = $derived(alone || against.foes.length > 0);
</script>

<article class="card against">
  {#if titled}
    <div class="row apart head">
      <span class="name">{against.title}</span>
      {#if against.sure}<span class="muted small">{against.sure}</span>{/if}
    </div>
  {/if}
  {#if against.faces.length > 0}
    <div class="faces">
      {#each against.faces as face, index (index)}
        <div>
          <Piece piece={face.piece} size={alone ? 50 : 42} />
          <span class="strong fit">{face.piece.name}</span>
          <span class="small {face.alert ? 'tone-tie' : 'muted'}">{face.detail}</span>
        </div>
      {/each}
    </div>
  {/if}
  {#each against.foes as foe, index (index)}
    <div class="foe">
      <Piece piece={foe.piece} size={44} />
      <span class="said"><span class="strong">{foe.piece.name}</span><span class="muted small">{foe.detail}</span></span>
      <span class="items">{#each foe.items as item, place (place)}<Piece piece={item} size={28} />{/each}</span>
    </div>
  {/each}
  {#if against.mix.length > 0}
    <div class="mix" class:two={against.mix.length === 2}>
      <span class="bar">{#each against.mix as part, index (index)}<i style:flex={part.percent}></i>{/each}</span>
      {#each against.mix as part, index (index)}<span class="part"><b>{part.percent}%</b> {part.label}</span>{/each}
    </div>
  {/if}
  {#if against.worth.length > 0 || against.alerts.length > 0 || against.note}
    <div class="rule"></div>
    {#each against.worth as line, index (index)}
      <div class="row apart worth">
        <span>{line.label}</span>
        <span><span class="muted">{line.before}</span><span class="muted to">→</span><b>{line.after}</b></span>
      </div>
    {/each}
    {#each against.alerts as alert, index (index)}
      <div class="row alert">
        {#if alert.piece}<Piece piece={alert.piece} size={34} />{/if}
        <span class="said"><span class="strong tone-{alert.tone}">{alert.title}</span>{#if alert.text}<span class="muted">{alert.text}</span>{/if}</span>
      </div>
    {/each}
    {#if against.note}<p class="muted small spare-3">{against.note}</p>{/if}
  {/if}
</article>

<style>
  .against .rule {
    margin: 12px 0 10px;
  }
  .head {
    margin-bottom: 14px;
  }
  .faces {
    display: flex;
    justify-content: space-between;
    gap: 6px;
    font-size: 14px;
    line-height: 1.25;
    text-align: center;
  }
  .faces > div {
    display: grid;
    flex: 0 1 72px;
    justify-items: center;
    align-content: start;
  }
  .faces :global(.piece) {
    margin-bottom: 5px;
  }
  .faces .fit {
    max-width: 100%;
  }
  .foe {
    display: grid;
    grid-template-columns: 44px 1fr auto;
    gap: 0 12px;
    align-items: center;
    margin-top: 12px;
  }
  .items {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: 6px;
    max-width: 130px;
  }
  .said {
    display: grid;
    line-height: 1.25;
  }
  .mix {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 9px 12px;
    margin-top: 14px;
  }
  .mix.two {
    flex-wrap: nowrap;
    margin-top: 12px;
  }
  .part {
    white-space: nowrap;
  }
  .mix.two .part:nth-child(2) {
    order: -1;
  }
  .bar {
    display: flex;
    flex: 1 0 100%;
    gap: 3px;
    height: 8px;
  }
  .two .bar {
    flex: 1;
  }
  .bar i {
    border-radius: 5px;
    background: var(--text);
  }
  .bar i + i {
    background: var(--muted);
    opacity: 0.55;
  }
  .bar i + i + i {
    opacity: 0.25;
  }
  .worth + .worth {
    margin-top: 4px;
  }
  .to {
    padding: 0 5px;
  }
  .worth + .alert,
  .alert + .alert {
    margin-top: 9px;
  }
  p {
    margin-top: 7px;
  }
</style>
