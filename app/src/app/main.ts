import { mount } from "svelte";
import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("Thiếu điểm gắn ứng dụng.");
mount(App, { target });
