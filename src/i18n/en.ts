import type { Problem } from "@/types/app";
import type { PhonePlatform } from "@/types/device";

/** Every text of the app. `ar.ts` has the same ones in Arabic. */
export const en = {
  navigation: {
    label: "Main",
    connect: "Connect",
    control: "Control",
    displays: "Displays",
    devices: "Devices",
    settings: "Settings",
    expand: "Expand sidebar",
    collapse: "Collapse sidebar",
  },
  phones: { ios: "iPhone", android: "Android" } as Record<PhonePlatform, string>,
  connect: {
    title: "Connect",
    description: "Pair a phone with this computer.",
    heading: "Turn your phone into a second screen",
    text: "Show a screen of this computer on an iPhone or Android phone, and use it by touch. For now the phone mirrors a screen you already have.",
    start: "Connect a phone",
    scan: "Scan this code",
    code: "Code to scan with your phone",
    steps: [
      "Use the same Wi-Fi on your phone and this computer.",
      "Point the iPhone or Android camera at the code and open the link.",
      "Allow the phone here on the computer.",
    ],
    firewall: "If Windows asks about the network, allow Duoview.",
    cancel: "Cancel",
  },
  approval: {
    title: (phone: string) => `Allow this ${phone} to connect?`,
    /** The abilities are a finished list, or empty. */
    sees: (abilities: string) =>
      abilities
        ? `It will see your screen and can ${abilities}.`
        : "It will see your screen.",
    advice: "Only allow a phone you are holding.",
    address: "Its address:",
    mouse: "use your mouse",
    type: "type in any app",
    media: "control media",
    lock: "lock this computer",
    allow: "Allow",
    deny: "Don't allow",
  },
  phone: {
    connected: "Connected",
    starting: "Starting the picture",
    disconnect: "Disconnect",
    address: "Address",
    size: "Picture size",
    frames: "Frames per second",
    data: "Data",
    delay: "Network delay",
    measuring: "Measuring",
    encoder: "Video encoder",
    graphicsCard: "Graphics card",
    processor: "Processor",
    note: "The frame rate drops when nothing on the screen moves.",
  },
  control: {
    title: "Control",
    description: "What your phone can do on this computer.",
    touch: "Touch and trackpad",
    touchDetail:
      "Use your mouse, scroll, and choose which screen the phone shows.",
    keyboard: "Keyboard and shortcuts",
    keyboardDetail: "Type in any app, switch windows, copy and paste, and more.",
    media: "Media and volume",
    mediaDetail: "Play, pause, skip, and change the volume.",
    lock: "Lock the computer",
    lockDetail:
      "Unlocking still needs your password or PIN, here on the computer.",
    connected:
      "Your phone is connected. Tap Control on it to open the keyboard, shortcuts and trackpad. Changes here work at once.",
    disconnected:
      "Connect your phone, then tap Control on it to open the keyboard, shortcuts and trackpad.",
    onPicture: "On the picture",
    asTrackpad: "As a trackpad",
    tap: "Tap",
    drag: "Drag",
    hold: "Hold",
    twoFingers: "Two fingers",
    slide: "Slide",
    tapSlide: "Tap, then slide",
    twoTap: "Tap with two fingers",
    twoSlide: "Slide two fingers",
    clickThere: "Click there",
    click: "Click",
    dragging: "Drag",
    rightClick: "Right-click",
    scroll: "Scroll",
    move: "Move the mouse",
  },
  displays: {
    title: "Displays",
    description: "Choose which screen your phone shows.",
    legend: "Screen to show on the phone",
    missing:
      "The screen you chose is not connected. Choose another one to show it on your phone.",
    main: "main screen",
    shown: "On your phone",
    willShow: "Will be shown",
    extra: "Extra screen",
    extraDetail:
      "To use your phone as an extra screen, Windows needs a virtual display driver, which Duoview does not install. Its screen shows up in this list like any other.",
  },
  devices: {
    title: "Devices",
    description: "The phone that is connected to this computer.",
    empty: "No phones connected",
    emptyDetail:
      "Connect an iPhone or Android phone and it will show up here. One phone can be connected at a time.",
    go: "Go to Connect",
  },
  settings: {
    title: "Settings",
    description: "The language, and how the picture on your phone looks.",
    language: "Language",
    languageDetail: "Also for the page on your phone, the next time you scan.",
    quality: "Picture quality",
    smooth: "Smooth",
    smoothDetail: "Up to 1280 pixels, for slow Wi-Fi",
    balanced: "Balanced",
    balancedDetail: "Up to 1920 pixels",
    sharp: "Sharp",
    sharpDetail: "Up to 2560 pixels, for fast Wi-Fi",
    about: "About",
    app: "App",
    version: "Version",
    system: "Desktop system",
  },
  /** Rust writes its messages in English already. */
  problem: (problem: Problem): string => problem.message,
};

export type Messages = typeof en;
