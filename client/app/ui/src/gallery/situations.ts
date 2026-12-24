import type { View } from "../lib/types";

const files = import.meta.glob<Record<string, View>>("../overlay/fixtures/situations/*.json", {
  eager: true,
  import: "default",
});

/** What the core draws in each situation, by language. */
export const situations = new Map(
  Object.entries(files).map(([path, views]) => [path.slice(path.lastIndexOf("/") + 1, -".json".length), views]),
);
