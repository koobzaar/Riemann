<script lang="ts">
  import type { Spread, Tone } from "../lib/types";

  let {
    spread,
    tone,
    zero = null,
    best = null,
  }: {
    spread: Spread | null;
    tone: Tone;
    zero?: number | null;
    /** The one the list is compared with. */
    best?: number | null;
  } = $props();

  const share = (value: number) => `${value * 100}%`;
</script>

<span class="scale" class:loss={tone === "down"}>
  {#if zero !== null}<s class="zero" style:left={share(zero)}></s>{/if}
  {#if best !== null}<s style:left={share(best)}></s>{/if}
  {#if spread}
    <i style:left={share(spread.low)} style:width={share(spread.high - spread.low)}></i>
    <b style:left={share(spread.at)}></b>
  {/if}
</span>

<style>
  .scale {
    position: relative;
    display: block;
    align-self: stretch;
  }
  s {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--line);
  }
  .zero {
    background: color-mix(in oklab, var(--muted) 55%, transparent);
  }
  i {
    position: absolute;
    top: calc(50% - 3px);
    height: 6px;
    border-radius: 6px;
    background: var(--up-soft);
  }
  b {
    position: absolute;
    top: calc(50% - 5px);
    width: 10px;
    height: 10px;
    margin-left: -5px;
    border-radius: 50%;
    background: var(--up);
  }
  .loss i {
    background: var(--down-soft);
  }
  .loss b {
    background: var(--down);
  }
</style>
