// WebView2's Print dialog can outlive the mouse region that opened it over the game.
export function blockBrowserDialogs(target: Pick<Window, "addEventListener">) {
  target.addEventListener("contextmenu", (event) => event.preventDefault());
  target.addEventListener("keydown", (event) => {
    if (event.ctrlKey && event.key.toLowerCase() === "p") event.preventDefault();
  });
}
