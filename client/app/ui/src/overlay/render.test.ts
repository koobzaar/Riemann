// Renders the overlay's components from views the engine draws (crates/core/src/engine/tests.rs
// keeps the fixtures equal to them), so a broken template fails here and not in a match.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { render } from "svelte/server";
import type { BadgeView, PanelView, View } from "../lib/types.ts";
import Badge from "./Badge.svelte";
import Offers from "./Offers.svelte";
import Panel from "./Panel.svelte";

const fixture = <T>(name: string): T =>
  JSON.parse(readFileSync(new URL(`./fixtures/${name}.json`, import.meta.url), "utf8")) as T;

const count = (html: string, pattern: RegExp) => html.match(new RegExp(pattern, "g"))?.length ?? 0;

function panel(view: PanelView): string {
  const props = { panel: view, at: { x: 72, y: 120 }, scale: 1, onmove: () => {}, ondrop: () => {} };
  return render(Panel, { props }).body;
}

test("Arena ranks each card on the card itself and fills the Build panel like Mayhem", () => {
  const view = fixture<View>("arena_offer");
  assert.equal(view.badges.length, 3);
  assert.equal(view.badges.filter((badge) => badge.first).length, 1);
  for (const badge of view.badges) {
    const html = render(Badge, { props: { badge } }).body;
    assert.ok(html.includes(badge.name) && html.includes(badge.value[0]));
    assert.ok(badge.icon && html.includes(badge.icon), "the card's icon");
    assert.ok(html.includes(badge.why[0]!.text), "the main reason; the rest is in the hover aside");
    assert.equal(count(html, /class="card-ring/), badge.first ? 1 : 0);
  }
  assert.ok(view.panel?.body?.layout === "arena");
  const body = view.panel.body;
  const html = panel(view.panel);
  assert.ok(body.champion && html.includes(body.champion.label) && html.includes(body.champion.tile.icon!));
  assert.ok(body.opponent && html.includes(body.opponent.label));
  for (const face of body.opponent.champions) assert.ok(html.includes(face.icon!), face.name);
  assert.ok(body.route && html.includes(body.route.detail));
  for (const step of body.route.steps) assert.ok(html.includes(step.icon!), step.name);
  assert.ok(html.includes(body.mix) && html.includes(body.phase));
});

test("the Arena shop shows the next buy, alternatives, boots and a sale", () => {
  const view = fixture<View>("arena_offer");
  assert.ok(view.panel?.body?.layout === "arena");
  const item = view.panel.body.route!.steps[0]!;
  const tile = { ...item, reason: "Top 4 61% · 5.793 partidas · posição média 3,09", step: "next" as const };
  const shop = {
    ...view.panel.body,
    hero: { label: "Compre agora · 3300g", tile, stat: ["+1,2 pp", "up"] as [string, "up"], games: tile.reason, tie: null },
    choices: [{ tile: { ...item, id: "alt", name: "Cutelo" }, stat: ["+0,4 pp", "up"] as [string, "up"] }],
    boots: { kind: "compact" as const, label: "Botas", tile: { ...item, id: "boots", name: "Grevas" } },
    run: "Bigornas 9/10",
    notice: "Role novamente",
  };
  const html = panel({ ...view.panel, body: shop });
  for (const text of ["Compre agora · 3300g", "+1,2 pp", tile.reason, "Cutelo", "+0,4 pp", "Grevas", "Bigornas 9/10", "Role novamente"]) {
    assert.ok(html.includes(text), text);
  }
});

test("a recorded Mayhem offer draws each ranked augment above its own card", () => {
  const { badges } = fixture<View>("mayhem_offer");
  assert.equal(badges.length, 3);
  assert.equal(badges.filter((badge) => badge.first).length, 1);
  for (const badge of badges) {
    const html = render(Badge, { props: { badge } }).body;
    const { left, right, top } = badge.card;
    const width = Math.max(120, (right - left) * 0.9);
    assert.match(html, new RegExp(`left: ${(left + right) / 2 - width / 2}px; top: ${top - 10}px; width: ${width}px`));
    assert.ok(html.includes(badge.value[0]), badge.value[0]);
    assert.equal(count(html, /class="card-ring/), badge.first ? 1 : 0, "only the best card is ringed");
  }
});

test("a trap badge and its reasons render", () => {
  const badge: BadgeView = {
    ...fixture<View>("mayhem_offer").badges[1]!,
    trap: true,
    power_ranked: false,
    icon: "augment-card.png",
    why: [{ code: "", icon_url: null, letter: "I", text: "Combina com Inventor Apex", tone: "up", value: "+0,16" }],
  };
  const html = render(Badge, { props: { badge } }).body;
  assert.match(html, /class="badge[^"]* trap"/);
  assert.ok(html.includes("Combina com Inventor Apex") && html.includes("+0,16"));
  assert.ok(html.includes('src="augment-card.png"'));
  delete badge.icon;
  assert.ok(!render(Badge, { props: { badge } }).body.includes("augment-card.png"));
});

test("the opening picker offers one button per build and no route switch", () => {
  const view = fixture<PanelView>("mayhem_picker");
  assert.equal(view.body?.layout, "picker");
  const html = panel(view);
  const builds = view.body?.layout === "picker" ? view.body.builds : [];
  assert.equal(count(html, /<button class="build/), builds.length);
  for (const build of builds) assert.ok(html.includes(build.name), build.name);
  assert.equal(count(html, /<button class="switch/), 0);
});

test("a held route keeps the switch to release it", () => {
  const view = fixture<PanelView>("mayhem_route");
  const html = panel(view);
  assert.equal(view.switch_build, "↺ Soltar rota");
  assert.match(html, /<button class="switch[^>]*>↺ Soltar rota<\/button>/);
  assert.equal(count(html, /<button class="build/), 0);
  assert.ok(count(html, /class="tile/) > 0, "the route's items");
});

test("a minimized panel draws only its bar", () => {
  const view = { ...fixture<PanelView>("mayhem_route"), minimized: true, switch_build: null, body: null };
  const html = panel(view);
  assert.ok(html.includes(view.bar));
  assert.equal(count(html, /<button class="switch/), 0);
  assert.equal(count(html, /class="tile/), 0);
});

test("card hover reveals evidence while the default focus keeps only the item and margin", () => {
  const { cards, badges } = fixture<View>("mayhem_offer");
  const best = badges.find(b => b.first)!;
  const props = { cards, badges, strings: {}, stage: { width: 1920, height: 1080 }, panel: null };
  const idle = render(Offers, { props: { ...props, cursor: null } }).body;
  assert.ok(idle.includes(best.evidence.item![0]) && idle.includes(best.evidence.margin!));
  assert.ok(!idle.includes(best.evidence.interval!));
  for (const b of badges) {
    const cursor = { x: b.card.left + 1, y: b.card.top + 1 };
    const hovered = render(Offers, { props: { ...props, cursor } }).body;
    if (b.evidence.games && b.evidence.interval) {
      assert.ok(hovered.includes(b.evidence.games) && hovered.includes(b.evidence.interval));
      assert.ok(hovered.includes('class="interval '), "draws the 90% interval plot");
    } else {
      assert.ok(!hovered.includes(best.evidence.interval!) && !hovered.includes("null"));
      assert.ok(hovered.includes(b.evidence.power![1]));
    }
    assert.equal(count(hovered, /<button/), 0);
  }
});

test("the side card stays off a card that has no badge yet", () => {
  const { cards, badges } = fixture<View>("mayhem_offer");
  const outer = cards[0]!;
  const others = badges.filter((badge) => badge.card.left !== outer.left);
  assert.equal(others.length, 2);
  const props = { cards, badges: others, strings: {}, stage: { width: 1920, height: 1080 }, panel: null, cursor: null };
  const html = render(Offers, { props }).body;
  assert.match(html, new RegExp(`<aside[^>]*right: ${1920 - outer.left + 20}px`));
});

test("the recorded route keeps the starter separate and compares defense after penetration", () => {
  const view = fixture<PanelView>("mayhem_route");
  const body = view.body;
  assert.ok(body?.layout === "track");
  const html = panel(view);
  assert.ok(html.includes(body.tear_for!) && html.includes(body.steps[0]!.name));
  assert.ok(html.includes(body.hero!.tile.reason));
  for (const choice of body.footer.choices) assert.ok(html.includes(choice.tile.name));
  assert.ok(html.includes(body.footer.defense!.context));
  for (const chip of body.footer.defense!.chips) assert.ok(html.includes(chip.ratio));
});
