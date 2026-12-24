<script lang="ts">
  import type { Track } from "../lib/types";
  import BootsPair from "./BootsPair.svelte";
  import FirstBuy from "./FirstBuy.svelte";
  import HeldRow from "./HeldRow.svelte";
  import HeroItem from "./HeroItem.svelte";
  import Notes from "./Notes.svelte";
  import RivalList from "./RivalList.svelte";
  import SaleCard from "./SaleCard.svelte";
  import Slots from "./Slots.svelte";
  import StepList from "./StepList.svelte";
  import TileRow from "./TileRow.svelte";

  let { track, focus }: { track: Track; focus: string | null } = $props();
  const main = $derived(track.main);
</script>

<Slots slots={track.slots} size={44} />
{#if track.record}<p class="muted small record">{track.record}</p>{/if}
{#if track.notes.length > 0}<div class="notes"><Notes notes={track.notes} /></div>{/if}
{#if track.first}<FirstBuy first={track.first} />{/if}

{#if main.kind === "buy"}
  <HeroItem hero={main} lead={track.first === null} />
{:else if main.kind === "sale"}
  <SaleCard sale={main} />
{:else if main.kind === "anvils"}
  <div class="rest">
    <div class="name">{main.title}</div>
    <p class="muted">{main.text}</p>
  </div>
  <div class="anvils">
    {#each { length: main.target }, index (index)}<i class:done={index < main.done}></i>{/each}
  </div>
  <div class="row apart"><b>{main.count}</b><span class="muted detail">{main.detail}</span></div>
{:else}
  <div class="rest">
    <div class="name">{main.title}</div>
    <p class="muted">{main.text}</p>
  </div>
{/if}

{#each track.rivals as list, index (index)}<RivalList {list} {focus} />{/each}
{#if track.sales.length > 0}
  <div class="rule"></div>
  {#each track.sales as sale, index (index)}<SaleCard {sale} small />{/each}
{/if}
{#if track.later}<StepList steps={track.later} {focus} />{/if}
{#if track.boots.length > 0}<div class="spare-4"><BootsPair boots={track.boots} /></div>{/if}
{#if track.tiles}<TileRow tiles={track.tiles} />{/if}
{#if track.held}
  <div class="spare-1">
    <div class="rule"></div>
    <HeldRow held={track.held} />
  </div>
{/if}

<style>
  .record {
    margin-top: 13px;
    text-wrap: balance;
  }
  .notes {
    display: grid;
    gap: 12px;
    margin-top: 17px;
  }
  .rest {
    margin: 22px 0 4px;
  }
  .rest p {
    margin-top: 4px;
  }
  .anvils {
    display: flex;
    gap: 7px;
    margin: 14px 0 9px;
  }
  .anvils i {
    flex: 1;
    height: 10px;
    border-radius: 6px;
    background: var(--line);
  }
  .anvils .done {
    background: var(--text);
  }
  .row > b {
    flex: none;
  }
  .detail {
    text-align: right;
    text-wrap: balance;
  }
</style>
