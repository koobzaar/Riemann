<script lang="ts">
  import { situations } from "./situations";

  const SIZES = ["1920x1080", "2560x1440", "1280x720", "3440x1440", "1920x1200", "1024x768"];

  let language = $state("en_us");
  let name = $state("dead");
  let size = $state("1920x1080");
  let theme = $state("light");
  let ledger = $state("open");
  let room = $state(1200);

  const names = $derived(Object.keys(situations.get(language) ?? {}));
  const [width, height] = $derived(size.split("x").map(Number) as [number, number]);
  const scale = $derived(Math.min(1, room / width));
  const address = $derived(`?${new URLSearchParams({ view: name, lang: language, theme, ledger })}`);
</script>

<header>
  <label>Situation <select bind:value={name}>{#each names as one (one)}<option>{one}</option>{/each}</select></label>
  <label>Language <select bind:value={language}>{#each situations.keys() as one (one)}<option>{one}</option>{/each}</select></label>
  <label>Screen <select bind:value={size}>{#each SIZES as one (one)}<option>{one}</option>{/each}</select></label>
  <label>Theme <select bind:value={theme}><option>light</option><option>graphite</option></select></label>
  <label>Reasons <select bind:value={ledger}><option>open</option><option>brief</option></select></label>
</header>
<main bind:clientWidth={room} style:height="{height * scale}px">
  <iframe title={name} src={address} {width} {height} style:transform="scale({scale})"></iframe>
</main>

<style>
  :global(body) {
    margin: 0;
    background: #202227;
    color: #f3f3f5;
    font: 15px/1.4 "Segoe UI", system-ui, sans-serif;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    gap: 8px 20px;
    padding: 12px 16px;
  }
  select {
    margin-left: 6px;
    font: inherit;
  }
  main {
    overflow: hidden;
  }
  iframe {
    border: 0;
    transform-origin: 0 0;
  }
</style>
