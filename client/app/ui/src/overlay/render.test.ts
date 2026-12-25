// Renders the stage from the views the core draws (crates/core/src/view/tests.rs keeps the file
// equal to them), so what a template forgets fails here and not in a match.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { render } from "svelte/server";
import type { View } from "../lib/types.ts";
import { DEFAULT_LAYOUT, stageOf } from "./layout.ts";
import Stage from "./Stage.svelte";

const situations = Object.entries(
  JSON.parse(readFileSync(new URL("./fixtures/situations/en_us.json", import.meta.url), "utf8")) as Record<string, View>,
);

function draw(view: View, hovered: string | null = null, details_open = true): string {
  const props = {
    view,
    stage: stageOf(1920, 1080),
    layout: { ...DEFAULT_LAYOUT, details_open },
    hovered,
    theme: "dark" as const,
    onplace: () => {},
    ondrop: () => {},
    onfold: () => {},
  };
  return render(Stage, { props }).body;
}

const plain = (html: string) => html.replaceAll("&amp;", "&").replaceAll("&lt;", "<").replaceAll("&quot;", '"');

/** What a player reads or hears of the page: its texts and the names of its pictures. */
function said(html: string): string {
  const names = [...html.matchAll(/(?:alt|aria-label)="([^"]*)"/g)].map(([, name]) => name);
  return plain([...html.replace(/<!--.*?-->/g, "").split(/<[^>]*>/), ...names].join("\n"));
}

/** Every text of `value`, with where it is; ids, addresses and codes are none. */
function texts(value: unknown, at = ""): [at: string, text: string][] {
  const codes = ["id", "ids", "icon", "item", "kind", "layout", "letter", "mark", "mode", "place", "shape", "state", "tone"];
  if (typeof value === "string") return value === "" ? [] : [[at, value]];
  if (Array.isArray(value)) return value.flatMap((one, index) => texts(one, `${at}/${index}`));
  if (typeof value !== "object" || value === null) return [];
  return Object.entries(value).flatMap(([name, one]) =>
    codes.includes(name) && !at.endsWith("/effects/" + name) ? [] : texts(one, `${at}/${name}`),
  );
}

/** Every way the cursor can be over a situation. */
function hovers(view: View): (string | null)[] {
  const items = view.panel?.why.map((card) => `item:${card.piece.id}`) ?? [];
  const picks = view.badges.filter((badge) => badge.id !== "").map((badge) => `pick:${badge.id}`);
  return [null, ...items, ...picks];
}

test("everything the core says in a situation can be read on the page", () => {
  /** What the page leaves out on purpose. */
  const left = (view: View, at: string) =>
    // The tones of a badge and of a table's cells.
    /\/tag_tone$|\/values\/\d+\/1$/.test(at) ||
    // The third line of a badge stands in for the columns beside the cards.
    (at.endsWith("/extra") && view.cards.length < 4) ||
    // Four cards leave no room for the columns.
    (at.startsWith("/offer/") && view.cards.length > 3 && !at.startsWith("/offer/notice/")) ||
    // The reasons above it already say what the column is about.
    (at === "/panel/against/title" && (view.panel?.why.length ?? 0) > 0 && view.panel?.against?.foes.length === 0) ||
    // The strip has no tab, and a server that is silent takes the place of the title.
    (at === "/panel/title" && (view.panel?.body.layout === "strip" || view.offline !== null)) ||
    // The heads of columns that are not there.
    (/\/columns\//.test(at) && !at.includes("/table/"));
  for (const [name, view] of situations) {
    const page = hovers(view)
      .map((hovered) => said(draw(view, hovered)))
      .join("\n");
    for (const [at, text] of texts(view)) {
      if (!left(view, at)) assert.ok(page.includes(text), `${name}${at}: ${text}`);
    }
  }
});

test("no situation shows a value that is not there", () => {
  for (const [name, view] of situations) {
    for (const hovered of hovers(view)) {
      const html = draw(view, hovered);
      const wrong = /undefined|NaN|\[object|>null</.exec(html);
      assert.equal(wrong, null, `${name} ${hovered}: ${html.slice(Math.max(0, (wrong?.index ?? 0) - 80), (wrong?.index ?? 0) + 40)}`);
    }
  }
});

test("the reasons follow the cursor, and go back to the item the panel leads with", () => {
  const dead = situations.find(([name]) => name === "dead")![1];
  const [first, second] = dead.panel!.why;
  assert.ok(said(draw(dead)).includes(first!.title) && !said(draw(dead)).includes(second!.title));
  assert.ok(said(draw(dead, `item:${second!.piece.id}`)).includes(second!.title));
  assert.ok(said(draw(dead, "item:nothing_of_the_kind")).includes(first!.title));
});

test("folded, the details say no more than why the item under the cursor", () => {
  const dead = situations.find(([name]) => name === "dead")![1];
  const [first, second] = dead.panel!.why;
  const folded = (hovered: string | null) => {
    const page = said(draw(dead, hovered, false));
    return [first!.title, second!.title, dead.panel!.against!.faces[0]!.piece.name].map((text) => page.includes(text));
  };
  assert.deepEqual(folded(null), [false, false, false]);
  assert.deepEqual(folded(`item:${second!.piece.id}`), [false, true, false]);
});

test("a card that could not be read says so and never takes the focus", () => {
  const unread = situations.find(([name]) => name === "cards_unread")![1];
  const page = said(draw(unread, "pick:"));
  assert.ok(page.includes("Card not read"));
  assert.ok(page.includes(unread.offer!.effects[0]!.title));
});
