<script lang="ts">
  import { onMount } from "svelte";
  import { on, send, snapshot, strings as loadStrings, t, type Strings } from "./lib/bridge";
  import type { Controls, Info, Ocr, UiCommand } from "./lib/types";

  type Field = "chosen" | "weapon" | "backend";

  let controls = $state<Controls | null>(null);
  let info = $state<Info | null>(null);
  let ocr = $state<Ocr | null>(null);
  let strings = $state<Strings>({});
  let ready = $state(false);
  /** The refusal of the last command sent from each form, as a locale key. */
  let refused = $state<Record<string, string>>({});

  /** Card fields by card: a draft stays with the card it was typed for. */
  let corrections = $state<Record<string, string>>({});
  /** Card fields the player is typing in, as `editing` for the other fields. */
  let typing = $state<Record<string, boolean>>({});
  let chosen = $state("");
  let weapon = $state("");
  let backend = $state("");
  let backendKey = $state("");
  /** Fields the player is typing in: Rust's value does not overwrite them until they are sent. */
  let editing = $state<Record<Field, boolean>>({ chosen: false, weapon: false, backend: false });

  const s = (key: string, values?: Record<string, string>) => t(strings, key, values);
  const locale = $derived(info?.locale ?? null);
  const localeChoice = $derived(info && !info.auto_locale ? info.locale : "");

  async function submit(form: string, command: UiCommand, field?: Field): Promise<boolean> {
    const error = await send(command);
    if (error !== null) {
      refused[form] = error;
      return false;
    }
    delete refused[form];
    if (field) editing[field] = false;
    return true;
  }

  async function correct(card: string) {
    const text = corrections[card]?.trim() ?? "";
    if (await submit(`card-${card}`, { kind: "correct", card, text })) typing[card] = false;
  }
  const choose = () =>
    submit(
      "chosen",
      {
        kind: "chosen",
        texts: chosen
          .split(",")
          .map((text) => text.trim())
          .filter((text) => text.length > 0),
      },
      "chosen",
    );

  // A field takes Rust's value only when that value changes: a name Rust could not find stays
  // in the field for the player to fix.
  function showControls(next: Controls) {
    const previous = controls;
    controls = next;
    const names = next.chosen.join(", ");
    if (!editing.chosen && previous?.chosen.join(", ") !== names) chosen = names;
    if (!editing.weapon && (previous === null || previous.weapon !== next.weapon)) weapon = next.weapon ?? "";
    // A card read as the wrong name (two cards alike, one already chosen) is corrected like an
    // unread one: every field holds the name, or the text read, until the player types over it.
    const drafts: Record<string, string> = {};
    const kept: Record<string, boolean> = {};
    for (const { card, name, read } of next.cards) {
      kept[card] = typing[card] ?? false;
      drafts[card] = kept[card] ? (corrections[card] ?? "") : (name ?? read ?? "");
    }
    corrections = drafts;
    typing = kept;
    for (const key of Object.keys(refused)) {
      const card = key.startsWith("card-") ? key.slice(5) : null;
      if (card !== null && !next.cards.some((offered) => offered.card === card && offered.name === null)) delete refused[key];
    }
  }

  function showInfo(next: Info) {
    const previous = info;
    info = next;
    if (!editing.backend && previous?.backend !== next.backend) backend = next.backend;
    if (!editing.backend && previous?.backend_key !== next.backend_key) backendKey = next.backend_key;
  }

  /** A switch Rust refused goes back to Rust's state. */
  async function toggle(form: string, box: HTMLInputElement, command: UiCommand, current: boolean) {
    if (!(await submit(form, command))) box.checked = current;
  }

  onMount(() => {
    let alive = true;
    const listening = [on("controls", showControls), on("info", showInfo), on("ocr", (next) => (ocr = next))];
    Promise.all(listening)
      .then(snapshot)
      .then((latest) => {
        if (!alive) return;
        if (controls === null && latest.controls) showControls(latest.controls);
        if (info === null && latest.info) showInfo(latest.info);
        ocr ??= latest.ocr;
      })
      .catch((error: unknown) => console.error("snapshot", error));
    return () => {
      alive = false;
      for (const pending of listening) pending.then((stop) => stop()).catch((error: unknown) => console.error(error));
    };
  });

  $effect(() => {
    void locale;
    let current = true;
    loadStrings()
      .then((table) => {
        if (!current) return;
        strings = table;
        ready = true;
      })
      .catch((error: unknown) => console.error("strings", error));
    return () => {
      current = false;
    };
  });

  $effect(() => {
    document.documentElement.lang = locale?.replace("_", "-") ?? "en";
  });
</script>

{#snippet problem(form: string)}
  {#if refused[form]}<p class="problem" role="alert">{s(refused[form])}</p>{/if}
{/snippet}

{#if ready}<main>
  <h1>{s("controls.title")}</h1>

  {#if info && info.problems.length > 0}
    <ul class="problems" role="alert">
      {#each info.problems as text, index (index)}<li>{text}</li>{/each}
    </ul>
  {/if}

  <section>
    <h2>{s("controls.match")}</h2>
    <p class="status">{controls?.status ?? ""}</p>
    {#if controls?.mode || controls?.champion}
      <p class="muted">
        {[controls.mode && s(`controls.mode_${controls.mode}`), controls.champion].filter(Boolean).join(" · ")}
      </p>
    {/if}
    {#if ocr?.state === "loading"}
      <p class="muted">{s("controls.ocr_loading", { language: ocr.wanted })}</p>
    {:else if ocr?.state === "ready" && ocr.fallback}
      <p class="warning">{s("controls.ocr_fallback", { wanted: ocr.wanted, fallback: ocr.fallback })}</p>
    {:else if ocr?.state === "failed"}
      <p class="problem">{s("controls.ocr_failed", { wanted: ocr.wanted, error: ocr.error })}</p>
    {/if}
    {#if controls?.mode !== "arena"}
    <label class="check">
      <input
        type="checkbox"
        checked={controls?.confirm_mayhem ?? false}
        onchange={(event) =>
          toggle("mayhem", event.currentTarget, { kind: "confirm_mayhem", on: event.currentTarget.checked }, controls?.confirm_mayhem ?? false)}
      />
      {s("controls.confirm_mayhem")}
    </label>
    {@render problem("mayhem")}
    {/if}
  </section>

  {#if controls && controls.cards.length > 0}
    <section>
      <h2>{s("controls.cards")}</h2>
      {#if controls.mode === "arena"}<p class="muted">{s("controls.arena_cards")}</p>{/if}
      <ol>
        {#each controls.cards as { card, name } (card)}
          <li>
            <form
              onsubmit={(event) => {
                event.preventDefault();
                correct(card);
              }}
            >
              <input
                bind:value={corrections[card]}
                oninput={() => (typing[card] = true)}
                placeholder={s("controls.needs_correction")}
                aria-label={name ?? s("controls.needs_correction")}
              />
              <button>{s("controls.correct")}</button>
            </form>
            {@render problem(`card-${card}`)}
          </li>
        {/each}
      </ol>
    </section>
  {/if}

  <section>
    <h2>{s("controls.overlay")}</h2>
    <label class="check">
      <input
        type="checkbox"
        checked={controls?.overlay ?? true}
        onchange={(event) =>
          toggle("overlay", event.currentTarget, { kind: "overlay", on: event.currentTarget.checked }, controls?.overlay ?? true)}
      />
      {s("controls.overlay_on")}
    </label>
    {@render problem("overlay")}
  </section>

  <section>
    <h2 id="chosen">{s("controls.chosen")}</h2>
    <p class="muted">{s("controls.chosen_learned")}</p>
    {#if controls?.mode === "arena"}<p class="muted">{s("controls.arena_levels")}</p>{/if}
    <form
      onsubmit={(event) => {
        event.preventDefault();
        choose();
      }}
    >
      <input bind:value={chosen} oninput={() => (editing.chosen = true)} aria-labelledby="chosen" placeholder={s("controls.chosen_hint")} />
      <button>{s("controls.apply")}</button>
    </form>
    {@render problem("chosen")}
  </section>

  {#if controls?.mode !== "arena"}
  <section>
    <h2 id="weapon">{s("controls.weapon")}</h2>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        submit("weapon", { kind: "bind", text: weapon.trim() }, "weapon");
      }}
    >
      <input bind:value={weapon} oninput={() => (editing.weapon = true)} aria-labelledby="weapon" />
      <button>{s("controls.weapon_set")}</button>
    </form>
    {@render problem("weapon")}
  </section>
  {/if}

  <section>
    <h2>{s("controls.settings")}</h2>
    <label for="language">{s("controls.language")}</label>
    <select
      id="language"
      value={localeChoice}
      onchange={async (event) => {
        const select = event.currentTarget;
        if (!(await submit("locale", { kind: "locale", code: select.value }))) select.value = localeChoice;
      }}
    >
      <option value="">{s("controls.language_windows")}</option>
      {#each info?.locales ?? [] as choice (choice.code)}<option value={choice.code}>{choice.name}</option>{/each}
    </select>
    {@render problem("locale")}
    <label for="backend">{s("controls.backend")}</label>
    <form
      onsubmit={(event) => {
        event.preventDefault();
        submit("backend", { kind: "backend", url: backend.trim(), key: backendKey.trim() }, "backend");
      }}
    >
      <input id="backend" bind:value={backend} oninput={() => (editing.backend = true)} spellcheck="false" />
      <input
        id="backend-key"
        type="password"
        autocomplete="off"
        placeholder={s("controls.backend_key")}
        aria-label={s("controls.backend_key")}
        bind:value={backendKey}
        oninput={() => (editing.backend = true)}
      />
      <button>{s("controls.save")}</button>
    </form>
    {@render problem("backend")}
  </section>

  <footer>
    <span>{s("controls.sources")}</span>
    {#if info}<span>{s("controls.version", { version: info.version })}</span>{/if}
  </footer>
</main>{/if}

<style>
  :global(html, body) {
    margin: 0;
    background: var(--window-bg);
    color: var(--window-fg);
  }
  main {
    padding: 10px 14px 12px;
    font-size: 13px;
  }
  h1 {
    margin: 0 0 6px;
    color: var(--gold);
    font-size: 16px;
  }
  section {
    margin: 8px 0;
    padding: 8px 10px 10px;
    border: 1px solid var(--panel-edge);
    border-radius: 8px;
  }
  h2 {
    margin: 0 0 6px;
    color: var(--gold);
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  p,
  li {
    overflow-wrap: anywhere;
  }
  p {
    margin: 0 0 4px;
  }
  .status {
    font-size: 15px;
    font-weight: 700;
  }
  .muted {
    color: var(--window-muted);
  }
  .warning {
    color: var(--gold);
  }
  .problem,
  .problems {
    color: var(--down);
  }
  .problems {
    margin: 0;
    padding-left: 18px;
  }
  ol {
    margin: 0;
    padding-left: 20px;
  }
  li + li {
    margin-top: 4px;
  }
  form {
    display: flex;
    gap: 6px;
  }
  label {
    display: block;
    margin: 6px 0 4px;
    color: var(--window-muted);
  }
  label.check {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--window-fg);
  }
  input:not([type="checkbox"]),
  select {
    flex: 1;
    min-width: 0;
    box-sizing: border-box;
    padding: 5px 8px;
    border: 1px solid var(--panel-edge);
    border-radius: 6px;
    background: var(--panel-bg);
    color: var(--window-fg);
    font: inherit;
  }
  select {
    width: 100%;
  }
  input:focus,
  select:focus {
    outline: 1px solid var(--gold);
  }
  input[type="checkbox"] {
    accent-color: var(--gold);
  }
  button {
    flex: none;
    padding: 5px 10px;
    border: 1px solid var(--gold);
    border-radius: 6px;
    background: transparent;
    color: var(--gold);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button:hover {
    background: var(--gold);
    color: var(--panel-bg);
  }
  footer {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-top: 6px;
    color: var(--window-muted);
    font-size: 11px;
  }
</style>
