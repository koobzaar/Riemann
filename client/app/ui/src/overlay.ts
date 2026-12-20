import "./lib/theme.css";
import { mount } from "svelte";
import Overlay from "./Overlay.svelte";
import { blockBrowserDialogs } from "./overlay/browser";

blockBrowserDialogs(window);
const target = document.getElementById("app");
if (target) mount(Overlay, { target });
