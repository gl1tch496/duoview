// The page a phone opens after scanning the code. It shows the computer's screen
// and sends touches back. It has no build step and works the same on iPhone and
// Android. `src-tauri/src/devices/pairing.rs` serves it.
"use strict";

const video = document.getElementById("screen");
const panel = document.getElementById("panel");
const title = document.getElementById("title");
const text = document.getElementById("text");
const retry = document.getElementById("retry");
const openMenu = document.getElementById("open");
const menu = document.getElementById("menu");
const fullscreen = document.getElementById("fullscreen");
const fill = document.getElementById("fill");
const screens = document.getElementById("screens");
const disconnect = document.getElementById("disconnect");

const secret = location.hash.slice(1);

/** The answers of `Refusal` in pairing.rs. */
const refusals = {
  code: ["This code has expired", "Show a new code on your computer and scan it."],
  busy: ["Another phone is connecting", "Try again in a moment."],
  denied: ["Not allowed", "The request was turned down on the computer."],
  offer: ["This browser is not supported", "Update it, or try another browser."],
};

function say(heading, message, canRetry = false) {
  title.textContent = t(heading);
  text.textContent = t(message);
  retry.hidden = !canRetry;
  panel.hidden = false;
  menu.close();
  openMenu.hidden = true;
  openControls.hidden = true;
  toggleControls(false);
  document.body.classList.remove("live");
}

function phonePlatform() {
  const agent = navigator.userAgent;
  if (/Android/i.test(agent)) return "android";
  // An iPad says that it is a Mac, but a Mac has no touchscreen.
  const pad = /Macintosh/.test(agent) && navigator.maxTouchPoints > 1;
  return pad || /iPhone|iPad|iPod/.test(agent) ? "ios" : null;
}

async function connect() {
  const platform = phonePlatform();
  if (!platform) {
    say("Open this on your phone", "Duoview works with iPhone and Android.");
    return;
  }
  if (!secret) {
    say(...refusals.code);
    return;
  }
  say("Allow this phone", "Answer the question on your computer.");

  const peer = new RTCPeerConnection();
  const touches = peer.createDataChannel("touch");
  const receiver = peer.addTransceiver("video", {
    direction: "recvonly",
  }).receiver;
  // Shows each frame at once instead of saving some up.
  if ("jitterBufferTarget" in receiver) receiver.jitterBufferTarget = 0;
  if ("playoutDelayHint" in receiver) receiver.playoutDelayHint = 0;

  let ended = false;
  const end = () => {
    if (ended) return;
    ended = true;
    peer.close();
    video.srcObject = null;
    say("Disconnected", "Scan a new code on your computer to connect again.");
  };
  // Listens from the start, because the computer speaks first.
  followMenu(touches, end);

  peer.ontrack = ({ track }) => {
    video.srcObject = new MediaStream([track]);
    video.play().catch(() => {});
  };
  peer.onconnectionstatechange = () => {
    if (["disconnected", "failed", "closed"].includes(peer.connectionState)) {
      end();
    }
  };
  touches.onclose = end;
  addEventListener("pagehide", () => peer.close(), { once: true });

  try {
    await peer.setLocalDescription();
    const response = await fetch("/connect", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ secret, platform, offer: peer.localDescription }),
    });
    if (!response.ok) {
      const reason = await response.text();
      ended = true;
      peer.close();
      say(...(refusals[reason] ?? refusals.offer), reason === "busy");
      return;
    }
    say("Connecting", "Starting the picture.");
    await peer.setRemoteDescription(await response.json());
  } catch {
    if (ended) return;
    ended = true;
    peer.close();
    say(
      "Could not reach your computer",
      "Check that both are on the same Wi-Fi, then try again.",
      true,
    );
    return;
  }

  video.onplaying = () => {
    panel.hidden = true;
    document.body.classList.add("live");
    openMenu.hidden = false;
    showAbilities(abilities);
  };
  followTouches(touches);
  sendAction = (action) => {
    if (touches.readyState === "open") touches.send(JSON.stringify(action));
  };
}

// Touch ---------------------------------------------------------------------

const DRAG_DISTANCE = 8;
const HOLD_TIME = 500;
/** Wheel units for each pixel a finger moves. One notch is 120. */
const SCROLL_SPEED = 2.5;

/**
 * Turns touches into mouse actions: tap to click, drag to drag, hold for the
 * right button, and two fingers to scroll.
 */
function followTouches(channel) {
  const fingers = new Map();
  /** "waiting" until the gesture is clear, then "drag", "scroll" or "done". */
  let gesture = "done";
  let start = null;
  let hold = 0;
  let middle = null;

  const send = (type, at, more) => {
    if (channel.readyState !== "open") return;
    channel.send(JSON.stringify({ type, ...onScreen(at), ...more }));
  };
  const center = () => {
    const all = [...fingers.values()];
    const sum = all.reduce((a, b) => ({ x: a.x + b.x, y: a.y + b.y }));
    return { x: sum.x / all.length, y: sum.y / all.length };
  };

  video.addEventListener("pointerdown", (event) => {
    if (padMode) return;
    event.preventDefault();
    video.setPointerCapture(event.pointerId);
    const at = { x: event.clientX, y: event.clientY };
    fingers.set(event.pointerId, at);
    clearTimeout(hold);
    if (fingers.size === 1) {
      gesture = "waiting";
      start = at;
      hold = setTimeout(() => {
        gesture = "done";
        send("menu", start);
        navigator.vibrate?.(10);
      }, HOLD_TIME);
    } else if (fingers.size === 2 && gesture === "waiting") {
      gesture = "scroll";
      middle = center();
    }
  });

  video.addEventListener("pointermove", (event) => {
    if (!fingers.has(event.pointerId)) return;
    const at = { x: event.clientX, y: event.clientY };
    fingers.set(event.pointerId, at);
    if (gesture === "waiting") {
      if (Math.hypot(at.x - start.x, at.y - start.y) < DRAG_DISTANCE) return;
      clearTimeout(hold);
      gesture = "drag";
      send("down", start);
    }
    if (gesture === "drag") {
      send("move", at);
    } else if (gesture === "scroll" && fingers.size >= 2) {
      const now = center();
      // The page follows the fingers, as it does on a phone.
      send("scroll", now, {
        dx: (middle.x - now.x) * SCROLL_SPEED,
        dy: (now.y - middle.y) * SCROLL_SPEED,
      });
      middle = now;
    }
  });

  const finish = (event) => {
    if (!fingers.delete(event.pointerId)) return;
    clearTimeout(hold);
    const at = { x: event.clientX, y: event.clientY };
    if (gesture === "drag") {
      send("up", at);
    } else if (gesture === "waiting" && event.type === "pointerup") {
      send("down", start);
      send("up", start);
    }
    gesture = "done";
  };
  video.addEventListener("pointerup", finish);
  video.addEventListener("pointercancel", finish);
}

/** Where a touch is on the computer's screen, from 0 to 1. */
function onScreen({ x, y }) {
  const box = video.getBoundingClientRect();
  const width = video.videoWidth || box.width;
  const height = video.videoHeight || box.height;
  // Filling cuts off the edges. Fitting leaves empty space around the picture.
  const choose = video.classList.contains("fill") ? Math.max : Math.min;
  const scale = choose(box.width / width, box.height / height);
  const left = box.left + (box.width - width * scale) / 2;
  const top = box.top + (box.height - height * scale) / 2;
  return {
    x: (x - left) / (width * scale),
    y: (y - top) / (height * scale),
  };
}

// Menu ----------------------------------------------------------------------

/**
 * An iPhone can only show a video in full screen, not a page. Its own player
 * then takes the touches, so the picture can only be watched.
 */
const canFillPage = document.fullscreenEnabled;
const canPlayFull = !canFillPage && "webkitEnterFullscreen" in video;

function showFullscreenState() {
  fullscreen.hidden = !canFillPage && !canPlayFull;
  fullscreen.textContent = t(
    document.fullscreenElement
      ? "Leave full screen"
      : canPlayFull
        ? "Full screen, only to watch"
        : "Full screen",
  );
}

function followMenu(channel, end) {
  const ask = (wish) => {
    if (channel.readyState === "open") channel.send(JSON.stringify(wish));
  };
  openMenu.onclick = () => {
    showFullscreenState();
    // Stays hidden unless the computer answers with more than one screen.
    screens.hidden = true;
    ask({ type: "screens" });
    menu.showModal();
  };
  channel.onmessage = ({ data }) => {
    const answer = JSON.parse(data);
    if (answer.abilities) {
      showAbilities(answer.abilities);
      return;
    }
    screens.querySelectorAll("button").forEach((button) => button.remove());
    for (const { id, name } of answer.screens) {
      const button = document.createElement("button");
      button.type = "button";
      button.textContent = name;
      button.ariaPressed = String(id === answer.shown);
      button.onclick = () => {
        ask({ type: "screen", id });
        menu.close();
      };
      screens.append(button);
    }
    screens.hidden = answer.screens.length < 2;
  };
  disconnect.onclick = end;
}

fullscreen.addEventListener("click", async () => {
  try {
    if (canPlayFull) {
      video.webkitEnterFullscreen();
    } else if (document.fullscreenElement) {
      await document.exitFullscreen();
    } else {
      await document.documentElement.requestFullscreen({
        navigationUI: "hide",
      });
    }
    menu.close();
  } catch {
    fullscreen.textContent = t("This browser refused full screen");
  }
});
// Leaving the player pauses the video on an iPhone.
video.addEventListener("webkitendfullscreen", () => {
  video.play().catch(() => {});
});

fill.addEventListener("click", () => {
  fill.ariaPressed = String(video.classList.toggle("fill"));
  menu.close();
});

document.getElementById("close").addEventListener("click", () => menu.close());
menu.addEventListener("click", (event) => {
  // The dialog itself is only hit outside its content.
  const box = menu.getBoundingClientRect();
  const outside = event.clientY < box.top || event.clientY > box.bottom;
  if (event.target === menu && outside) menu.close();
});

retry.addEventListener("click", connect);
video.addEventListener("contextmenu", (event) => event.preventDefault());

// By then controls.js has loaded too.
addEventListener("DOMContentLoaded", connect);
