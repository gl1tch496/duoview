// The phone's control panel: a trackpad, a keyboard, shortcuts and media keys.
// `src-tauri/src/input/action.rs` reads what it sends.
"use strict";

const controls = document.getElementById("controls");
const openControls = document.getElementById("open-controls");
const padButton = document.getElementById("pad");
const typing = document.getElementById("typing");

/** What the computer allows. It tells the phone, and again after each change. */
let abilities = { touch: false, keyboard: false, media: false, lock: false };
let tab = null;
/** Whether the picture works as a trackpad instead of being touched directly. */
let padMode = false;
/** Sends one message to the computer. Set while connected. */
let sendAction = () => {};

const key = (name, more) => ({ type: "key", key: name, ...more });
const ctrl = { ctrl: true };
const win = { win: true };
const alt = { alt: true };
const shift = { shift: true };

const keys = [
  ["Esc", key("escape")],
  ["Tab", key("tab")],
  ["⌫", key("backspace"), { repeat: true, name: "Backspace" }],
  ["Del", key("delete"), { repeat: true, name: "Delete" }],
  ["Enter", key("enter")],
  ["Home", key("home")],
  ["←", key("left"), { repeat: true, name: "Left" }],
  ["↑", key("up"), { repeat: true, name: "Up" }],
  ["↓", key("down"), { repeat: true, name: "Down" }],
  ["→", key("right"), { repeat: true, name: "Right" }],
  ["End", key("end")],
  ["Page up", key("pageup"), { repeat: true }],
  ["Page down", key("pagedown"), { repeat: true }],
  ["Space", key("space")],
];

const shortcuts = [
  ["Start", key("win")],
  ["Switch app", key("tab", alt)],
  ["All windows", key("tab", win)],
  ["Desktop", key("d", win)],
  ["Copy", key("c", ctrl)],
  ["Cut", key("x", ctrl)],
  ["Paste", key("v", ctrl)],
  ["Select all", key("a", ctrl)],
  ["Undo", key("z", ctrl)],
  ["Redo", key("y", ctrl)],
  ["Save", key("s", ctrl)],
  ["Find", key("f", ctrl)],
  ["Files", key("e", win)],
  ["Search", key("s", win)],
  ["Settings", key("i", win)],
  ["Screenshot", key("s", { ...win, ...shift })],
  ["New tab", key("t", ctrl)],
  ["Close tab", key("w", ctrl)],
  ["Next tab", key("tab", ctrl)],
  ["Reload", key("r", ctrl)],
  ["Back", key("left", alt)],
  ["Forward", key("right", alt)],
  ["Zoom in", key("plus", ctrl)],
  ["Zoom out", key("minus", ctrl)],
  ["Full screen", key("f11")],
  ["Task manager", key("escape", { ...ctrl, ...shift })],
  ["Close window", key("f4", alt)],
];

const media = [
  ["Previous", { type: "media", action: "previous" }],
  ["Play or pause", { type: "media", action: "play" }],
  ["Next", { type: "media", action: "next" }],
  ["Quieter", { type: "media", action: "quieter" }, { repeat: true }],
  ["Mute", { type: "media", action: "mute" }],
  ["Louder", { type: "media", action: "louder" }, { repeat: true }],
];

// Buttons -------------------------------------------------------------------

/** The keys to hold for the next one, such as Ctrl. */
const held = new Set();

function useHeld() {
  const holding = Object.fromEntries([...held].map((name) => [name, true]));
  held.clear();
  showHeld();
  return holding;
}

function showHeld() {
  document.querySelectorAll("[data-hold]").forEach((button) => {
    button.ariaPressed = String(held.has(button.dataset.hold));
  });
}

const REPEAT_AFTER = 400;
const REPEAT_EVERY = 60;

function addButtons(place, list) {
  for (const [label, action, options = {}] of list) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = t(label);
    if (options.name) button.ariaLabel = t(options.name);
    const press = () => {
      const more = action.type === "key" ? useHeldWith(action) : {};
      sendAction({ ...action, ...more });
    };
    let timer = 0;
    let repeated = false;
    const stop = () => clearTimeout(timer);
    button.addEventListener("click", () => {
      // The click that ends a long press is not another one.
      if (!repeated) press();
      repeated = false;
    });
    if (options.repeat) {
      const again = () => {
        repeated = true;
        press();
        timer = setTimeout(again, REPEAT_EVERY);
      };
      button.addEventListener("pointerdown", () => {
        stop();
        repeated = false;
        timer = setTimeout(again, REPEAT_AFTER);
      });
      for (const end of ["pointerup", "pointercancel", "pointerleave"]) {
        button.addEventListener(end, stop);
      }
      button.addEventListener("contextmenu", (event) => event.preventDefault());
    }
    place.append(button);
  }
}

/** Held keys join a shortcut's own ones. */
function useHeldWith(action) {
  const holding = useHeld();
  for (const name of ["ctrl", "alt", "shift", "win"]) {
    if (action[name]) holding[name] = true;
  }
  return holding;
}

addButtons(document.getElementById("keys"), keys);
addButtons(document.getElementById("shortcut-keys"), shortcuts);
addButtons(document.getElementById("media-keys"), media);
document.querySelectorAll("[data-hold]").forEach((button) => {
  button.addEventListener("click", () => {
    const name = button.dataset.hold;
    if (!held.delete(name)) held.add(name);
    showHeld();
  });
});
document.getElementById("lock").addEventListener("click", () => {
  sendAction({ type: "lock" });
});
// Keeps the phone's keyboard open while its helper keys are used.
controls.addEventListener("mousedown", (event) => {
  if (event.target.closest("button")) event.preventDefault();
});

// Typing --------------------------------------------------------------------

/** What the computer has received of the text in the field. */
let typed = [];

/**
 * Sends what changed in the field. Comparing the whole text also catches words that
 * the phone completes or corrects later.
 */
function sendTyping() {
  const now = Array.from(typing.value);
  let same = 0;
  while (same < now.length && same < typed.length && now[same] === typed[same]) {
    same += 1;
  }
  const removed = typed.length - same;
  const added = now.slice(same).join("");
  if (held.size > 0 && removed === 0 && /^[a-z0-9]$/i.test(added)) {
    sendAction(key(added.toLowerCase(), useHeld()));
    typing.value = typed.join("");
    return;
  }
  if (removed > 0) sendAction(key("backspace", { times: Math.min(removed, 200) }));
  if (added) sendAction({ type: "text", text: added });
  typed = now;
}

function clearTyping() {
  typing.value = "";
  typed = [];
}

typing.addEventListener("input", (event) => {
  // Enter arrives as a line break from some phone keyboards.
  if (typing.value.includes("\n") && event.inputType !== "insertFromPaste") {
    typing.value = typing.value.replaceAll("\n", "");
    sendTyping();
    sendAction(key("enter"));
    clearTyping();
    return;
  }
  sendTyping();
});
typing.addEventListener("keydown", (event) => {
  if (event.isComposing) return;
  if (event.key === "Enter") {
    event.preventDefault();
    sendAction(key("enter", useHeld()));
    clearTyping();
  } else if (event.key === "Backspace" && typing.value === "") {
    sendAction(key("backspace"));
  }
});
// A click or a key moves the cursor, so older text can no longer be corrected.
document.getElementById("keys").addEventListener("click", clearTyping);
document.getElementById("shortcut-keys").addEventListener("click", clearTyping);
video.addEventListener("pointerdown", clearTyping);

// Panel ---------------------------------------------------------------------

const tabs = [...document.querySelectorAll("[data-tab]")];

function showTab(name) {
  tab = name;
  for (const button of tabs) {
    const chosen = button.dataset.tab === name;
    button.ariaPressed = String(chosen);
    document.getElementById(button.dataset.tab).hidden = !chosen;
  }
  fitPicture();
}

function toggleControls(open = controls.hidden) {
  controls.hidden = !open;
  openControls.ariaExpanded = String(open);
  if (!open) typing.blur();
  fitPicture();
}

/** Keeps the picture above the panel, and the panel above the phone's keyboard. */
function fitPicture() {
  const view = window.visualViewport;
  const covered = view ? innerHeight - view.height - view.offsetTop : 0;
  const style = document.documentElement.style;
  style.setProperty("--keyboard", `${Math.max(0, Math.round(covered))}px`);
  style.setProperty("--controls", `${controls.hidden ? 0 : controls.offsetHeight}px`);
}

function setPadMode(on) {
  padMode = on;
  padButton.ariaPressed = String(on);
}

/** Only offers what the computer allows. */
function showAbilities(now) {
  abilities = now;
  const can = {
    keyboard: now.keyboard,
    shortcuts: now.keyboard,
    media: now.media || now.lock,
  };
  tabs.forEach((button) => (button.hidden = !can[button.dataset.tab]));
  padButton.hidden = !now.touch;
  if (!now.touch) setPadMode(false);
  document.getElementById("media-keys").hidden = !now.media;
  document.getElementById("lock").hidden = !now.lock;
  const first = tabs.find((button) => !button.hidden)?.dataset.tab;
  openControls.hidden = !document.body.classList.contains("live") ||
    (!first && !now.touch);
  if (openControls.hidden) toggleControls(false);
  if (!can[tab]) showTab(first ?? null);
  fitPicture();
}

tabs.forEach((button) => {
  button.addEventListener("click", () => showTab(button.dataset.tab));
});
padButton.addEventListener("click", () => setPadMode(!padMode));
openControls.addEventListener("click", () => toggleControls());
document.getElementById("close-controls").addEventListener("click", () => {
  toggleControls(false);
});
window.visualViewport?.addEventListener("resize", fitPicture);
window.visualViewport?.addEventListener("scroll", fitPicture);
addEventListener("resize", fitPicture);

// Trackpad ------------------------------------------------------------------

/** Pixels on the computer for each one a finger moves. */
const PAD_SPEED = 1.8;
const PAD_SCROLL = 2.5;
const TAP_DISTANCE = 6;
const TAP_TIME = 300;

/**
 * Works like a laptop's trackpad: slide to move the mouse, tap to click, tap with
 * two fingers to right-click, slide two fingers to scroll, and tap then slide to drag.
 */
function followTrackpad() {
  const fingers = new Map();
  let most = 0;
  let moved = false;
  let began = 0;
  let lastTap = 0;
  let again = false;
  let dragging = false;
  // Moves are added up and sent once for each frame, which spares the network.
  let sum = { dx: 0, dy: 0, sx: 0, sy: 0 };
  let frame = 0;

  const flush = () => {
    cancelAnimationFrame(frame);
    frame = 0;
    const { dx, dy, sx, sy } = sum;
    // Keeps the part that is less than a pixel, so slow moves stay exact.
    const x = Math.round(dx);
    const y = Math.round(dy);
    sum = { dx: dx - x, dy: dy - y, sx: 0, sy: 0 };
    if (x || y) sendAction({ type: "nudge", dx: x, dy: y });
    if (sx || sy) sendAction({ type: "wheel", dx: sx, dy: sy });
  };

  video.addEventListener("pointerdown", (event) => {
    if (!padMode) return;
    event.preventDefault();
    video.setPointerCapture(event.pointerId);
    if (fingers.size === 0) {
      most = 0;
      moved = false;
      began = event.timeStamp;
      again = began - lastTap < TAP_TIME;
    }
    const at = { x: event.clientX, y: event.clientY };
    fingers.set(event.pointerId, { ...at, from: at });
    most = Math.max(most, fingers.size);
  });

  video.addEventListener("pointermove", (event) => {
    const finger = fingers.get(event.pointerId);
    if (!finger) return;
    if (!moved) {
      const { from } = finger;
      const far = Math.hypot(event.clientX - from.x, event.clientY - from.y);
      if (far < TAP_DISTANCE) return;
      moved = true;
      if (again && most === 1) {
        dragging = true;
        sendAction({ type: "press" });
      }
    }
    const dx = event.clientX - finger.x;
    const dy = event.clientY - finger.y;
    finger.x = event.clientX;
    finger.y = event.clientY;
    if (fingers.size === 1 && most === 1) {
      sum.dx += dx * PAD_SPEED;
      sum.dy += dy * PAD_SPEED;
    } else if (fingers.size >= 2) {
      // The page follows the fingers. Each one moves it by its share.
      sum.sx -= (dx * PAD_SCROLL) / fingers.size;
      sum.sy += (dy * PAD_SCROLL) / fingers.size;
    }
    frame ||= requestAnimationFrame(flush);
  });

  const finish = (event) => {
    if (!fingers.delete(event.pointerId) || fingers.size > 0) return;
    flush();
    sum = { dx: 0, dy: 0, sx: 0, sy: 0 };
    if (dragging) {
      dragging = false;
      sendAction({ type: "release" });
    } else if (
      !moved &&
      event.type === "pointerup" &&
      event.timeStamp - began < TAP_TIME
    ) {
      sendAction({ type: "click", button: most > 1 ? "right" : "left" });
      lastTap = most > 1 ? 0 : event.timeStamp;
    }
  };
  video.addEventListener("pointerup", finish);
  video.addEventListener("pointercancel", finish);
}
followTrackpad();
