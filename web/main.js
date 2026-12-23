import init from "./monstermalspiel.js";

document.addEventListener("touchmove", (event) => event.preventDefault(), { passive: false });
document.addEventListener("gesturestart", (event) => event.preventDefault());
document.addEventListener("contextmenu", (event) => event.preventDefault());

// Safari does not reliably turn taps of an Apple Pencil into clicks.
document.addEventListener("touchend", clickButtonUnderPencil, { passive: false });

function clickButtonUnderPencil(event) {
  const touch = event.changedTouches[0];
  const button = touch.target.closest("button");
  const released = document.elementFromPoint(touch.clientX, touch.clientY);
  if (touch.touchType === "stylus" && button?.contains(released)) {
    event.preventDefault();
    button.click();
  }
}

await init();

if ("serviceWorker" in navigator) {
  navigator.serviceWorker.register("./sw.js");
}
