// The overlay in a browser, over an outline of the game: `npm run gallery`. For development only,
// it is no part of the build.

import { mount } from "svelte";

const target = document.getElementById("app");
const query = new URLSearchParams(location.search);
if (target) {
  if (query.has("view")) {
    const { play } = await import("./gallery/play.svelte");
    play(target, query);
  } else {
    const { default: Gallery } = await import("./gallery/Gallery.svelte");
    mount(Gallery, { target });
  }
}
