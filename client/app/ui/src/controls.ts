import "./lib/theme.css";
import { mount } from "svelte";
import Controls from "./Controls.svelte";
import { reportErrors } from "./lib/bridge";

reportErrors(window);
const target = document.getElementById("app");
if (target) mount(Controls, { target });
