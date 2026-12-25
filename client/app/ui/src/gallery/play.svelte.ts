// Stands in for Rust: answers the page's calls with the views the core drew, and tells it where
// the cursor is as src-tauri/src/runtime/tracker.rs does.

import { emit } from "@tauri-apps/api/event";
import { mockIPC, mockWindows } from "@tauri-apps/api/mocks";
import { mount } from "svelte";
import type { DesignRect, Info, UiCommand, View } from "../lib/types";
import Overlay from "../Overlay.svelte";
import { contains, DEFAULT_LAYOUT, stageOf } from "../overlay/layout";
import Game from "./Game.svelte";
import { situations } from "./situations";

export function play(target: HTMLElement, query: URLSearchParams) {
  const locale = query.get("lang") ?? "en_us";
  const views = situations.get(locale);
  const first = views?.[query.get("view") ?? ""];
  if (views === undefined || first === undefined) {
    target.textContent = `no such situation: ${location.search}`;
    return;
  }

  const game = $state<{ view: View }>({ view: first });
  let hovers: DesignRect[] = [];
  let over: DesignRect | null = null;
  let info: Info = {
    version: "0.0.0",
    locale,
    auto_locale: false,
    locales: [],
    theme: query.get("theme") === "light" ? "light" : "dark",
    layout: { ...DEFAULT_LAYOUT, details_open: query.has("details"), size: Number(query.get("size") ?? 1) },
    problems: [],
  };

  const tell = (event: string, payload: unknown) => {
    emit(event, payload).catch((error: unknown) => console.error(event, error));
  };
  const show = (name: string) => {
    game.view = views[name] ?? game.view;
    tell("view", $state.snapshot(game.view));
  };

  function obey(command: UiCommand) {
    if (command.kind === "toggle_panel") show(game.view.panel?.body.layout === "strip" ? "dead" : "fight_saving");
    if (command.kind === "want") show(command.item === null ? "dead" : "dead_chosen");
    if (command.kind === "switch_build") show("start_builds");
    if (command.kind === "select_build") show("dead_yours");
    if (command.kind === "layout") {
      const { kind: _, ...layout } = command;
      info = { ...info, layout };
      tell("info", info);
    }
  }

  mockWindows("overlay");
  mockIPC(
    (command, payload) => {
      const args = payload as { command: UiCommand; hovers: DesignRect[]; message: string };
      if (command === "snapshot") return { view: $state.snapshot(game.view), info };
      if (command === "regions") hovers = args.hovers;
      if (command === "send") obey(args.command);
      if (command === "page_error") console.error(args.message);
      return null;
    },
    { shouldMockEvents: true },
  );

  if (query.get("game") !== "0") mount(Game, { target, props: { game } });
  mount(Overlay, { target });

  addEventListener("pointermove", ({ clientX, clientY }) => {
    const { scale } = stageOf(innerWidth, innerHeight);
    const at = { x: clientX / scale, y: clientY / scale };
    const region = hovers.find((rect) => contains(rect, at)) ?? null;
    if (region === over) return;
    over = region;
    tell("cursor", region && at);
  });
}
