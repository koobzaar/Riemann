<script lang="ts">
  import { t, type Strings } from "../lib/bridge";
  import type { Controls, Info, Ocr, UiCommand } from "../lib/types";
  import Piece from "../overlay/Piece.svelte";
  import Augments from "./Augments.svelte";
  import NameField from "./NameField.svelte";
  import Settings from "./Settings.svelte";

  let {
    controls,
    info,
    ocr,
    strings,
    choices,
    send,
  }: {
    controls: Controls;
    info: Info;
    ocr: Ocr | null;
    strings: Strings;
    /** Every augment of the match by name, with its id. */
    choices: ReadonlyMap<string, string>;
    /** Resolves to the locale key of a refusal. */
    send: (command: UiCommand) => Promise<string | null>;
  } = $props();

  let refused = $state<string | null>(null);

  const s = (key: string, values?: Record<string, string>) => t(strings, key, values);
  const { champion, message, mode, patch } = $derived(controls);
  const patched = $derived(patch ? s("controls.patch", { patch }) : null);
  const light = $derived(!controls.overlay ? "off" : message?.wrong ? "wrong" : "on");
  const about = $derived.by(() => {
    if (!controls.overlay) return s(champion ? "controls.off" : "controls.off_hint");
    if (!champion) return message?.text ?? "";
    return [mode && s(`controls.mode_${mode}`), patched].filter(Boolean).join(s("text.comma"));
  });
  // Before a match the game's language is a guess, and so would be what is missing to read it.
  const reader = $derived.by(() => {
    if (!champion) return null;
    if (ocr?.state === "failed") return s("controls.ocr_failed", { wanted: spoken(ocr.wanted), error: ocr.error });
    if (ocr?.state !== "ready" || !ocr.fallback) return null;
    return s("controls.ocr_fallback", { wanted: spoken(ocr.wanted), fallback: spoken(ocr.fallback) });
  });
  const problems = $derived([champion && message?.text, reader, ...info.problems, refused && s(refused)].filter(Boolean));

  /** `pt-BR` in the player's language. */
  function spoken(tag: string): string {
    return new Intl.DisplayNames([info.locale.replace("_", "-"), "en"], { type: "language" }).of(tag) ?? tag;
  }

  async function act(command: UiCommand): Promise<boolean> {
    refused = await send(command);
    return refused === null;
  }
</script>

<header class={light}>
  {#if champion}<span class="face"><Piece piece={champion} size={46} /><i></i></span>{/if}
  <div>
    <h1>{#if champion}{champion.name}{:else}<i></i>{s(controls.overlay ? "controls.on" : "controls.off")}{/if}</h1>
    <p role="status">{about}</p>
  </div>
  <button
    role="switch"
    aria-checked={controls.overlay}
    aria-label={s("tray.overlay")}
    onclick={() => act({ kind: "overlay", on: !controls.overlay })}
  ></button>
</header>

{#if problems.length > 0}
  <ul class="problems" role="alert">
    {#each problems as text, index (index)}
      <li class:warning={text === reader && ocr?.state === "ready"}>{text}</li>
    {/each}
  </ul>
{/if}

{#each controls.cards as { card, position, text, why } (`${position} ${card}`)}
  {@const about = why === "unknown" ? "unread" : why}
  <hr />
  <NameField
    label={s(`controls.card_${about}`, { position: String(position) })}
    action={s("controls.correct")}
    hint={s(mode === "arena" ? "controls.arena_cards" : `controls.card_${about}_hint`)}
    wrong={why === "unknown" ? s("controls.card_unknown", { text }) : null}
    {text}
    {choices}
    named={(name) => act({ kind: "correct", card, text: name })}
  />
{/each}

{#if champion}
  <hr />
  <Augments
    {controls}
    {choices}
    {s}
    add={(text) => act({ kind: "add_augment", text })}
    remove={(id) => act({ kind: "remove_augment", id })}
  />
{/if}

<hr />
<Settings {info} {s} {act} />
<hr />

<footer>
  <p>{s("controls.stays")}</p>
  <button onclick={() => act({ kind: "quit" })}>{s("controls.quit")}</button>
</footer>
<p class="origin">
  {[s("controls.version", { version: info.version }), champion ? null : patched].filter(Boolean).join(s("text.comma"))}<br />{s("controls.sources")}
</p>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 14px;
    --state: var(--up);
  }
  header.wrong {
    --state: var(--down);
  }
  header.off {
    --state: var(--muted);
  }
  header > div {
    flex: 1;
  }
  h1 {
    display: flex;
    align-items: center;
    gap: 10px;
    margin: 0;
    font: 400 25px/1.15 var(--serif);
    letter-spacing: -0.025em;
  }
  header p {
    margin-top: 4px;
    color: var(--muted);
  }
  i {
    flex: none;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--state);
  }
  .face {
    position: relative;
  }
  .face i {
    position: absolute;
    right: -2px;
    bottom: -2px;
    box-sizing: content-box;
    border: 3px solid var(--panel);
  }

  [role="switch"] {
    flex: none;
    position: relative;
    width: 48px;
    height: 28px;
    border-radius: 14px;
    background: var(--line);
    transition: background 0.18s;
  }
  [role="switch"]::after {
    content: "";
    position: absolute;
    left: 3px;
    top: 3px;
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background: var(--muted);
    transition:
      translate 0.18s cubic-bezier(0.3, 0.7, 0.2, 1),
      background 0.18s;
  }
  [aria-checked="true"] {
    background: var(--up);
  }
  [aria-checked="true"]::after {
    translate: 20px;
    background: var(--panel);
  }

  hr {
    height: 1px;
    margin: 18px 0;
    border: 0;
    background: var(--line);
  }
  .problems {
    display: grid;
    gap: 8px;
    margin: 16px 0 0;
    padding: 0;
    color: var(--down);
    font-size: 14px;
    list-style: none;
    overflow-wrap: anywhere;
  }
  .warning {
    color: var(--tie);
  }

  footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    font-size: 13.5px;
  }
  footer p,
  .origin {
    color: var(--muted);
  }
  footer button {
    flex: none;
    padding: 8px 16px;
    border-radius: 12px;
    background: var(--fill);
    font-weight: 600;
  }
  .origin {
    margin-top: 14px;
    font-size: 13px;
  }
</style>
