import "./lib/theme.css";
import { mount } from "svelte";
import Overlay from "./Overlay.svelte";
import { reportErrors } from "./lib/bridge";
import { blockBrowserDialogs } from "./overlay/browser";

reportErrors(window);
blockBrowserDialogs(window);
const target = document.getElementById("app");
if (target) mount(Overlay, { target });
