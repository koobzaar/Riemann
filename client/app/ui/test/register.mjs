// Lets `node --test` import Svelte components, compiled for the server, so tests can render them.
import { readFileSync } from "node:fs";
import { registerHooks, stripTypeScriptTypes } from "node:module";
import { fileURLToPath } from "node:url";
import { compile, compileModule } from "svelte/compiler";

registerHooks({
  // The UI imports its own TypeScript modules without the extension, as Vite resolves them.
  resolve(specifier, context, next) {
    try {
      return next(specifier, context);
    } catch (error) {
      if (!specifier.startsWith(".") || specifier.endsWith(".ts")) throw error;
      return next(`${specifier}.ts`, context);
    }
  },
  load(url, context, next) {
    if (!url.startsWith("file:") || !(url.endsWith(".svelte") || url.endsWith(".svelte.ts"))) {
      return next(url, context);
    }
    const filename = fileURLToPath(url);
    const text = readFileSync(filename, "utf8");
    const { js } = url.endsWith(".svelte")
      ? compile(text, { filename, generate: "server" })
      : compileModule(stripTypeScriptTypes(text), { filename, generate: "server" });
    return { format: "module", source: js.code, shortCircuit: true };
  },
});
