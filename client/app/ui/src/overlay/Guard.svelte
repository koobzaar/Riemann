<script lang="ts">
  import type { Snippet } from "svelte";

  // One card that cannot be drawn leaves the others on screen, and is tried again with the next
  // view.
  let { fresh, children }: { fresh: unknown; children: Snippet } = $props();

  let failed: { on: unknown; reset: () => void } | null = null;

  function fail(error: unknown, reset: () => void) {
    failed = { on: fresh, reset };
    reportError(error);
  }

  $effect(() => {
    const next = fresh;
    if (failed === null || failed.on === next) return;
    const { reset } = failed;
    failed = null;
    reset();
  });
</script>

<svelte:boundary onerror={fail}>{@render children()}</svelte:boundary>
