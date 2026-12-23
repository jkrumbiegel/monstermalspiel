import init from "./monstermalspiel.js";

document.addEventListener("touchmove", (event) => event.preventDefault(), { passive: false });
document.addEventListener("gesturestart", (event) => event.preventDefault());
document.addEventListener("contextmenu", (event) => event.preventDefault());

await init();

if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("./sw.js");
}
