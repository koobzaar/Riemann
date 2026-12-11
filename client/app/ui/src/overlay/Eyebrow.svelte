<script lang="ts">
  import type { Tone } from "../lib/types";

  let { label, tone = "muted", count }: { label: string; tone?: Tone; count?: string } = $props();
</script>

<div class="eyebrow">
  <span class="fit tone-{tone}">{label}</span>
  {#if count}<span class="count">{count}</span>{/if}
</div>

<style>
  .eyebrow {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    min-width: 0;
    height: 16px;
    font-size: 14px;
    font-weight: 600;
    line-height: 16px;
  }
  .count {
    flex: none;
    color: var(--gold);
  }
</style>
