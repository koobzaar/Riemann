<script lang="ts">
  import { send } from "../lib/bridge";
  import type { BuildCard, Footer as FooterData, Labeled } from "../lib/types";
  import Eyebrow from "./Eyebrow.svelte";
  import Footer from "./Footer.svelte";
  import { clickable } from "./regions.svelte";
  import Tile from "./Tile.svelte";

  let {
    strings = {},
    required,
    heading,
    hint,
    builds,
    footer,
  }: { strings?: Record<string,string>; required: Labeled | null; heading: string; hint: string; builds: BuildCard[]; footer: FooterData } = $props();

  function select(build: BuildCard) {
    send({ kind: "select_build", ids: build.ids }).then((refused) => refused && console.error(refused));
  }
</script>

{#if required}
  <Eyebrow label={required.label} tone="gold" />
  <div class="required">
    <Tile tile={required.tile} size={44} />
    <span class="fit">{required.tile.name}</span>
  </div>
  <hr />
{/if}
<div class="heading">
  <Eyebrow label={heading} />
  <span class="hint">{hint}</span>
</div>
{#each builds as build, index (index)}
  <button class="build" onclick={() => select(build)} {@attach clickable}>
    <span class="title">
      <span class="name fit">{build.name}</span>
      <span class="tag tone-{build.tag[1]}">{build.tag[0]}</span>
    </span>
    <span class="items">
      {#if build.starters.length}<span class="starter">{strings["graph.start"]}</span>{/if}
      {#each build.starters as starter, at (at)}
        <Tile tile={starter} size={34} />
        {#if at < build.starters.length - 1 || build.items.length > 0}<span class="link short"></span>{/if}
      {/each}
      {#each build.items as item, at (at)}
        {#if at > 0}<span class="link"></span>{/if}
        <Tile tile={item} size={build.items.length > 3 || build.starters.length ? 32 : 44} />
      {/each}
    </span>
  </button>
{/each}
<Footer {footer} />

<style>
  .required {
    display: flex;
    align-items: center;
    gap: 14px;
    margin: 6px 0 14px;
    font-size: 16px;
    font-weight: 700;
  }
  hr {
    margin: 0 0 12px;
    border: none;
    border-top: 1px solid var(--hairline);
  }
  .heading {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    margin-bottom: 8px;
  }
  .hint {
    flex: none;
    color: var(--gold);
    font-size: 10px;
    font-weight: 700;
  }
  .build {
    display: block;
    box-sizing: border-box;
    width: calc(100% + 12px);
    margin: 0 -6px 14px;
    padding: 6px 6px 8px;
    border: 1px solid var(--hairline);
    border-radius: 10px;
    background: var(--card-fill);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .build:hover {
    border-color: var(--gold-hi);
  }
  .title {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    height: 22px;
  }
  .name {
    font-size: 15px;
    font-weight: 700;
  }
  .tag {
    flex: none;
    font-size: 11px;
    font-weight: 700;
  }
  .items {
    display: flex;
    align-items: center;
    padding: 4px 3px 0;
  }
  .starter { max-width: 68px; font-size: 12px; margin-right: 6px; }
  .link {
    flex: none;
    width: 14px;
    height: 2px;
    margin: 0 4px;
    background: var(--hairline);
  }
  .link.short {
    width: 12px;
  }
</style>
