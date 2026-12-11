import "./lib/theme.css";
import { mount } from "svelte";
import Controls from "./Controls.svelte";

const target = document.getElementById("app");
if (target) mount(Controls, { target });
