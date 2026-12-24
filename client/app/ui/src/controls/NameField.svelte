<script lang="ts">
  import { untrack } from "svelte";

  let {
    label,
    action,
    hint,
    wrong = null,
    text = "",
    choices,
    focus = false,
    named,
    left,
  }: {
    label: string;
    /** On the button. */
    action: string;
    hint: string | null;
    /** What is wrong with the name given, in place of the hint. */
    wrong?: string | null;
    /** What the field starts with. */
    text?: string;
    /** Every name to pick from, with its id. */
    choices: ReadonlyMap<string, string>;
    focus?: boolean;
    /** Takes the id of a name on the list, or whatever was typed. */
    named: (text: string) => void;
    /** Esc was pressed. */
    left?: () => void;
  } = $props();

  const id = $props.id();
  // The player's from here on: a later reading does not write over what they type.
  let value = $state(untrack(() => text));

  function submit(event: SubmitEvent) {
    event.preventDefault();
    const [, name = "", level = ""] = /^(.*?)( \+\d)?$/.exec(value.trim()) ?? [];
    if (name) named((choices.get(name) ?? name) + level);
  }
</script>

<form onsubmit={submit}>
  <label for={id}>{label}</label>
  <div>
    <input
      {id}
      bind:value
      list="{id}-names"
      autocomplete="off"
      spellcheck="false"
      aria-describedby="{id}-hint"
      aria-invalid={wrong !== null}
      onkeydown={(event) => event.key === "Escape" && left?.()}
      {@attach (field) => {
        if (focus) field.focus();
      }}
    />
    <button>{action}</button>
  </div>
  <datalist id="{id}-names">
    {#each choices as [name, augment] (augment)}<option value={name}></option>{/each}
  </datalist>
  {#if wrong ?? hint}<p id="{id}-hint" class:wrong={wrong !== null} role={wrong === null ? null : "alert"}>{wrong ?? hint}</p>{/if}
</form>

<style>
  label {
    display: block;
    margin-bottom: 8px;
    font-weight: 600;
  }
  div {
    display: flex;
    gap: 8px;
  }
  input {
    flex: 1;
    padding: 8px 14px;
    border: 0;
    border-radius: 12px;
    background: var(--fill);
    color: inherit;
    font: inherit;
  }
  button {
    padding: 8px 16px;
    border-radius: 12px;
    background: var(--best);
    color: var(--on-best);
    font-weight: 600;
  }
  p {
    margin-top: 7px;
    color: var(--muted);
    font-size: 13.5px;
  }
  .wrong {
    color: var(--down);
  }
</style>
