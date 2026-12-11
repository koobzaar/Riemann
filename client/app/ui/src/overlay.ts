import "./lib/theme.css";
import { mount } from "svelte";
import Overlay from "./Overlay.svelte";

const target = document.getElementById("app");
if (target) mount(Overlay, { target });
