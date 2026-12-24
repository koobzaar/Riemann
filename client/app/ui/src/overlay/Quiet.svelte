<script lang="ts">
  import type { Offline } from "../lib/types";

  let { offline }: { offline: Offline } = $props();
</script>

<div class="quiet" role="status">
  <i class="signal"></i>
  <span><b class="strong">{offline.title}</b><span class="muted small">{offline.text}</span></span>
</div>

<style>
  .quiet {
    display: flex;
    align-items: center;
    gap: 12px;
    border-radius: 22px;
    padding: 9px 22px 10px 18px;
    background: var(--panel);
    box-shadow: var(--shade);
  }
  .quiet span {
    display: grid;
  }
  .signal {
    flex: none;
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--down);
  }
</style>
