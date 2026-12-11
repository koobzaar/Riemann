<script lang="ts">
  // Without an icon, the initial in a neutral square; without either, nothing.
  let { url, letter, size }: { url: string | null; letter: string; size: number } = $props();

  let broken = $state<string | null>(null);
  const icon = $derived(url !== broken ? url : null);
</script>

{#if icon}
  <img src={icon} alt="" draggable="false" style:--size="{size}px" onerror={() => (broken = icon)} />
{:else if letter || url}
  <span style:--size="{size}px">{letter.slice(0, 1)}</span>
{/if}

<style>
  img,
  span {
    flex: none;
    width: var(--size);
    height: var(--size);
    border-radius: calc(var(--size) / 5);
  }
  span {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: var(--icon-empty);
    color: var(--muted);
    font-size: 10px;
    font-weight: 700;
  }
</style>
