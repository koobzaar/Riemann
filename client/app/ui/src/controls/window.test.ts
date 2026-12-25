import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { render } from "svelte/server";
import type { Controls, Info, Ocr, Piece } from "../lib/types.ts";
import { DEFAULT_LAYOUT } from "../overlay/layout.ts";
import Window from "./Window.svelte";

const strings = JSON.parse(
  readFileSync(new URL("../../../../locales/en_us.json", import.meta.url), "utf8"),
) as Record<string, string>;

const jinx: Piece = { id: "jinx", name: "Jinx", icon: null, letter: "J", shape: "round" };
const waiting: Controls = {
  overlay: true,
  champion: null,
  mode: null,
  message: { text: "Waiting for a match", wrong: false },
  cards: [],
  chosen: [],
  room: false,
  refused: null,
  patch: null,
};
const playing: Controls = { ...waiting, champion: jinx, mode: "aram_mayhem", message: null, room: true, patch: "16.24" };
const info: Info = {
  version: "1.2.3",
  locale: "pt_br",
  auto_locale: false,
  locales: [],
  theme: "dark",
  layout: DEFAULT_LAYOUT,
  problems: [],
};

function draw(controls: Controls, ocr: Ocr | null = null, problems: string[] = []) {
  const props = { controls, info: { ...info, problems }, ocr, strings, choices: new Map(), send: async () => null };
  const page = render(Window, { props }).body;
  const text = (html = "") => html.replace(/<!--.*?-->/g, "").replace(/<[^>]*>/g, "|").replace(/\s*\|[\s|]*/g, "|");
  const [, light = ""] = /<header class="(\w+)/.exec(page) ?? [];
  const [, alerts] = /<ul class="problems.*?>(.*?)<\/ul>/s.exec(page) ?? [];
  return { light, header: text(/<header.*?<\/header>/s.exec(page)?.[0]), alerts: text(alerts), page: text(page) };
}

test("the window says that Riemann is on, what it is doing and what keeps it from working", () => {
  const silent = { text: "No answer", wrong: true };
  const seen = (controls: Controls) => {
    const { light, header, alerts } = draw(controls);
    return [light, header, alerts];
  };
  assert.deepEqual(seen(waiting), ["on", "|Riemann is on|Waiting for a match|", ""]);
  assert.deepEqual(seen({ ...waiting, message: silent }), ["wrong", "|Riemann is on|No answer|", ""]);
  assert.deepEqual(seen({ ...waiting, overlay: false }), ["off", "|Riemann is off|Nothing shows in the game|", ""]);
  assert.deepEqual(seen(playing), ["on", "|J|Jinx|ARAM: Mayhem, patch 16.24|", ""]);
  assert.deepEqual(seen({ ...playing, message: silent }), ["wrong", "|J|Jinx|ARAM: Mayhem, patch 16.24|", "|No answer|"]);
  assert.deepEqual(seen({ ...playing, overlay: false }), ["off", "|J|Jinx|Riemann is off|", ""]);
});

test("a missing language pack is told by the names of the languages, beside any other problem", () => {
  const ocr: Ocr = { state: "ready", wanted: "pt-BR", fallback: "en-US" };
  const { alerts } = draw(playing, ocr, ["settings.json: denied"]);
  assert.match(alerts, /português \(Brasil\).*inglês \(Estados Unidos\).*\|settings\.json: denied\|/);
  assert.equal(draw(playing, { ...ocr, fallback: null }).alerts, "");
  assert.equal(draw(waiting, ocr).alerts, "", "the language of the game is not known yet");
});

test("each card to name has its own field, two of the same picture included", () => {
  const card = { card: "7", text: "Goliath", why: "twice" as const };
  const { page } = draw({ ...playing, cards: [{ ...card, position: 1 }, { ...card, position: 2 }] });
  assert.ok(page.includes("Card 1 reads the same as another") && page.includes("Card 2 reads the same as another"));
});
