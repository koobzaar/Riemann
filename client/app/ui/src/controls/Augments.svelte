<script lang="ts">
  import type { Controls } from "../lib/types";
  import Piece from "../overlay/Piece.svelte";
  import NameField from "./NameField.svelte";

  let {
    controls,
    choices,
    s,
    add,
    remove,
  }: {
    controls: Controls;
    choices: ReadonlyMap<string, string>;
    s: (key: string, values?: Record<string, string>) => string;
    add: (text: string) => void;
    remove: (id: string) => void;
  } = $props();

  const held = $derived(controls.chosen.map(({ piece, level }) => `${piece.id} ${level}`).join());
  /** What was held when the field opened: once it changes, the field has done its work. */
  let opened = $state<string | null>(null);
  const adding = $derived(controls.room && opened === held);
</script>

<section>
  <h2 id="augments">{s("controls.chosen")}</h2>
  {#if controls.chosen.length === 0}<p>{s("controls.chosen_learned")}</p>{/if}
  <ul aria-labelledby="augments">
    {#each controls.chosen as { piece, level } (piece.id)}
      <li>
        <Piece {piece} size={28} />
        <span>{piece.name}{level > 1 ? ` +${level}` : ""}</span>
        <button aria-label={s("controls.remove", { name: piece.name })} onclick={() => remove(piece.id)}>
          <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2 2l8 8M10 2l-8 8" /></svg>
        </button>
      </li>
    {/each}
    {#if controls.room && !adding}
      <li class="add"><button onclick={() => (opened = held)}>{s("controls.add")}</button></li>
    {/if}
  </ul>
  {#if adding}
    <NameField
      label={s("controls.augment_name")}
      action={s("controls.add")}
      hint={controls.mode === "arena" ? s("controls.arena_levels") : null}
      wrong={controls.refused}
      {choices}
      focus
      named={add}
      left={() => (opened = null)}
    />
  {/if}
</section>

<style>
  h2 {
    margin: 0;
    font: inherit;
    font-weight: 600;
  }
  p {
    margin-top: 2px;
    color: var(--muted);
    font-size: 13.5px;
  }
  ul {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin: 10px 0 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    max-width: 100%;
    border-radius: 18px;
    padding: 4px 4px 4px 4px;
    background: var(--fill);
    font-size: 14px;
  }
  li button {
    flex: none;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    color: var(--muted);
  }
  li button:hover {
    background: var(--line);
    color: var(--text);
  }
  svg {
    width: 12px;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.5;
    stroke-linecap: round;
  }
  .add {
    padding: 0;
    background: none;
  }
  .add button {
    width: auto;
    height: 36px;
    padding: 0 15px;
    border: 1.5px dashed color-mix(in oklab, var(--muted) 60%, transparent);
    border-radius: 18px;
    color: inherit;
  }
  section > :global(form) {
    margin-top: 14px;
  }
</style>
