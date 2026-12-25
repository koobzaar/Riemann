<script lang="ts">
  import type { Info, Theme, UiCommand } from "../lib/types";
  import { DEFAULT_LAYOUT, SIZES } from "../overlay/layout";

  let {
    info,
    s,
    act,
  }: {
    info: Info;
    s: (key: string) => string;
    /** Whether Rust took the command. */
    act: (command: UiCommand) => Promise<boolean>;
  } = $props();

  const id = $props.id();
  const language = $derived(info.auto_locale ? "" : info.locale);
  const THEMES: Theme[] = ["dark", "light"];
  /** What the slider shows while it is dragged, until Rust says what holds. */
  let percent = $derived(Math.round(info.layout.size * 100));
  const moved = $derived(info.layout.bar !== null || info.layout.details !== null || info.layout.size !== 1);

  // What Rust refused goes back to what holds.
  async function speak(select: HTMLSelectElement) {
    if (!(await act({ kind: "locale", code: select.value }))) select.value = language;
  }
  async function wear(theme: Theme, choice: HTMLInputElement) {
    if (!(await act({ kind: "theme", theme }))) choice.checked = info.theme === theme;
  }
  async function resize() {
    if (!(await act({ kind: "layout", ...info.layout, size: percent / 100 }))) percent = Math.round(info.layout.size * 100);
  }
  const reset = () => act({ kind: "layout", ...DEFAULT_LAYOUT, details_open: info.layout.details_open });
</script>

<div class="row">
  <label for={id}>{s("controls.language")}</label>
  <span class="select">
    <select {id} value={language} onchange={(event) => speak(event.currentTarget)}>
      <option value="">{s("controls.language_windows")}</option>
      {#each info.locales as { code, name } (code)}<option value={code}>{name}</option>{/each}
    </select>
    <svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2 4l4 4 4-4" /></svg>
  </span>
</div>
<div class="row" role="radiogroup" aria-labelledby="{id}-theme">
  <span id="{id}-theme">{s("controls.theme")}</span>
  <span class="themes">
    {#each THEMES as theme (theme)}
      <label>
        <input
          type="radio"
          name={id}
          checked={info.theme === theme}
          onchange={(event) => wear(theme, event.currentTarget)}
        />
        <span>{s(`controls.theme_${theme}`)}</span>
      </label>
    {/each}
  </span>
</div>
<div class="row">
  <label for="{id}-size">{s("controls.size")}</label>
  <span class="size">
    <input
      id="{id}-size"
      type="range"
      min={SIZES.least * 100}
      max={SIZES.most * 100}
      step="5"
      bind:value={percent}
      onchange={resize}
    />
    <output for="{id}-size">{percent}%</output>
  </span>
</div>
{#if moved}
  <div class="row end"><button onclick={reset}>{s("controls.layout_reset")}</button></div>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }
  .row + .row {
    margin-top: 12px;
  }
  .select {
    position: relative;
  }
  select {
    appearance: none;
    padding: 8px 38px 8px 14px;
    border: 0;
    border-radius: 12px;
    background: var(--fill);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  option {
    background: var(--panel);
  }
  svg {
    position: absolute;
    top: 50%;
    right: 14px;
    width: 12px;
    translate: 0 -50%;
    fill: none;
    stroke: var(--muted);
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
    pointer-events: none;
  }
  .themes {
    display: flex;
    padding: 3px;
    border-radius: 13px;
    background: var(--fill);
  }
  .themes input {
    position: absolute;
    opacity: 0;
  }
  .themes label > span {
    display: block;
    padding: 6px 15px;
    border-radius: 10px;
    color: var(--muted);
    cursor: pointer;
  }
  input:checked + span {
    background: var(--best);
    color: var(--on-best);
    font-weight: 600;
  }
  input:focus-visible + span {
    outline: 2px solid var(--text);
    outline-offset: 2px;
  }
  .size {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  [type="range"] {
    appearance: none;
    width: 150px;
    height: 24px;
    margin: 0;
    background: none;
    cursor: pointer;
  }
  [type="range"]::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: 3px;
    background: var(--line);
  }
  [type="range"]::-webkit-slider-thumb {
    appearance: none;
    width: 20px;
    height: 20px;
    margin-top: -7px;
    border-radius: 50%;
    background: var(--text);
  }
  [type="range"]:focus-visible {
    outline: 2px solid var(--text);
    outline-offset: 2px;
    border-radius: 12px;
  }
  output {
    width: 42px;
    text-align: right;
  }
  .row.end {
    justify-content: flex-end;
    margin-top: 4px;
  }
  .end button {
    color: var(--muted);
    font-size: 13.5px;
  }
  .end button:hover {
    color: var(--text);
  }
</style>
