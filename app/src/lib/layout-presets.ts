/** Ready-made layouts to drop onto a profile's base or Fn layer. Keys are
 * named by where they sit (`KeyQ` is the key right of Tab), and a preset
 * only touches the keys it names. */
import type { LayoutKey } from "@/lib/layout-loader";

export type LayerName = "base" | "fn";

export interface Preset {
  id: string;
  name: string;
  hint: string;
  layer: LayerName;
  keys: [slot: number, entry: number[]][];
}

const key = (usage: number) => [0, 0, usage, 0];
const media = (code: number) => [3, 0, code, 0];
const mouse = (a: number, b = 0) => [1, 0, a, b];
const F_ROW: [string, number[]][] = [
  "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6",
  "Digit7", "Digit8", "Digit9", "Digit0", "Minus", "Equal",
].map((code, i) => [code, key(58 + i)]);
/** Up, left, down, right on I J K L. */
const IJKL: [string, number[]][] = [
  ["KeyI", key(82)], ["KeyJ", key(80)], ["KeyK", key(81)], ["KeyL", key(79)],
];
const letter = (c: string) => key(4 + c.charCodeAt(0) - 65);

// The keys an alternative alphabet moves. Both alphabets name all of them,
// so dropping one over the other leaves nothing behind.
const POSITIONS = [
  "Minus", "Equal",
  ..."QWERTYUIOP".split("").map((c) => `Key${c}`), "BracketLeft", "BracketRight",
  ..."ASDFGHJKL".split("").map((c) => `Key${c}`), "Semicolon", "Quote",
  ..."ZXCVBNM".split("").map((c) => `Key${c}`), "Comma", "Period", "Slash",
];

const SIGNS: Record<string, number> = {
  "-": 45, "=": 46, "[": 47, "]": 48, ";": 51, "'": 52, ",": 54, ".": 55, "/": 56,
};

/** One character per entry of `POSITIONS`. */
const alphabet = (chars: string): [string, number[]][] =>
  POSITIONS.map((code, i) => [code, chars[i] in SIGNS ? key(SIGNS[chars[i]]) : letter(chars[i])]);

interface Recipe {
  id: string;
  name: string;
  hint: string;
  layer: LayerName;
  keys: [string, number[]][];
}

const RECIPES: Recipe[] = [
  {
    id: "colemak",
    name: "Colemak",
    hint: "Keep your computer set to US QWERTY.",
    layer: "base",
    keys: alphabet("-=QWFPGJLUY;[]ARSTDHNEIO'ZXCVBKM,./"),
  },
  {
    id: "dvorak",
    name: "Dvorak",
    hint: "Keep your computer set to US QWERTY.",
    layer: "base",
    keys: alphabet("[]',.PYFGCRL/=AOEUIDHTNS-;QJKXBMWVZ"),
  },
  {
    id: "caps-ctrl",
    name: "Caps Lock as Ctrl",
    hint: "The Caps Lock key works as left Ctrl.",
    layer: "base",
    keys: [["CapsLock", key(224)]],
  },
  {
    id: "no-win",
    name: "Windows key off",
    hint: "No more dropping out of a game.",
    layer: "base",
    keys: [["MetaLeft", [0, 0, 0, 0]]],
  },
  {
    id: "wasd-arrows",
    name: "Arrows on WASD",
    hint: "Hold Fn for the arrow keys.",
    layer: "fn",
    keys: [["KeyW", key(82)], ["KeyA", key(80)], ["KeyS", key(81)], ["KeyD", key(79)]],
  },
  {
    id: "ijkl-nav",
    name: "Navigation on IJKL",
    hint: "Arrows on IJKL, Home and End on U and O, page keys on H and N.",
    layer: "fn",
    keys: [
      ...IJKL,
      ["KeyU", key(74)], ["KeyO", key(77)], ["KeyH", key(75)], ["KeyN", key(78)],
    ],
  },
  {
    id: "f-row",
    name: "F-keys on numbers",
    hint: "Fn with the number row gives F1 to F12.",
    layer: "fn",
    keys: F_ROW,
  },
  {
    id: "media",
    name: "Media keys",
    hint: "Z X C for previous, play and next. V B N for mute and volume.",
    layer: "fn",
    keys: [
      ["KeyZ", media(182)], ["KeyX", media(205)], ["KeyC", media(181)],
      ["KeyV", media(226)], ["KeyB", media(234)], ["KeyN", media(233)],
    ],
  },
  // The Fn layers of well-known 60% boards, as their makers print them. The
  // Ducky one differs in one place: WASD are arrows, not mouse movement.
  {
    id: "ducky",
    name: "Ducky One 2 Mini",
    hint: "Its Fn layer: arrows on WASD and IJKL, F-keys and more.",
    layer: "fn",
    keys: [
      ["Escape", key(53)], ...F_ROW, ["Backspace", key(76)],
      ["KeyW", key(82)], ["KeyA", key(80)], ["KeyS", key(81)], ["KeyD", key(79)],
      ["KeyQ", mouse(240)], ["KeyE", mouse(241)],
      ["KeyR", mouse(245, 1)], ["KeyF", mouse(245, 255)],
      ...IJKL,
      ["KeyY", key(73)], ["KeyO", key(72)], ["KeyP", key(75)], ["BracketLeft", key(74)],
      ["BracketRight", key(70)], ["Backslash", key(101)],
      ["KeyH", key(71)], ["Semicolon", key(78)], ["Quote", key(77)],
      ["KeyN", [3, 0, 146, 1]], ["KeyM", media(226)],
      ["Comma", media(234)], ["Period", media(233)],
    ],
  },
  {
    id: "poker",
    name: "Poker 3",
    hint: "Its Fn layer: arrows on IJKL, media on Q W E and S D F.",
    layer: "fn",
    keys: [
      ["Escape", key(53)], ...F_ROW, ["Backspace", key(76)],
      ...IJKL,
      ["KeyP", key(70)], ["BracketLeft", key(71)], ["BracketRight", key(72)],
      ["KeyH", key(74)], ["KeyN", key(77)], ["KeyU", key(75)], ["KeyO", key(78)],
      ["Semicolon", key(73)], ["Quote", key(76)], ["KeyZ", key(101)],
      ["KeyQ", media(182)], ["KeyW", media(205)], ["KeyE", media(181)],
      ["KeyS", media(234)], ["KeyD", media(233)], ["KeyF", media(226)],
    ],
  },
  {
    id: "hhkb",
    name: "HHKB",
    hint: "Its Fn layer: arrows on [ ; ' and /, Home and End on K and comma.",
    layer: "fn",
    keys: [
      ...F_ROW, ["Backslash", key(73)], ["Backspace", key(76)], ["Tab", key(57)],
      ["KeyI", key(70)], ["KeyO", key(71)], ["KeyP", key(72)],
      ["BracketLeft", key(82)], ["Semicolon", key(80)], ["Quote", key(79)], ["Slash", key(81)],
      ["KeyK", key(74)], ["Comma", key(77)], ["KeyL", key(75)], ["Period", key(78)],
      ["KeyA", media(234)], ["KeyS", media(233)], ["KeyD", media(226)],
    ],
  },
];

/** The presets this board has every key for. Standard keys comes from the
 * picture's factory entries, so a board without them has no such preset. */
export function presetsFor(layout: { keys: LayoutKey[]; grid?: boolean }): Preset[] {
  const slots = new Map<string, number>();
  const factory: Preset["keys"] = [];
  for (const k of layout.keys) {
    if (k.matrixIndex === null) continue;
    slots.set(k.code, k.matrixIndex);
    if (k.matrixEntry) factory.push([k.matrixIndex, [...k.matrixEntry]]);
  }
  const out: Preset[] = [];
  if (!layout.grid && factory.length) {
    out.push({
      id: "standard",
      name: "Standard keys",
      hint: "The base layer as the board shipped.",
      layer: "base",
      keys: factory,
    });
  }
  // Every key but Fn, so it is offered only where the picture says which
  // key that is.
  const isFn = (entry: number[]) => entry[0] === 10 && entry[1] === 1;
  if (!layout.grid && factory.some(([, e]) => isFn(e))) {
    out.push({
      id: "fn-empty",
      name: "Empty Fn layer",
      hint: "Removes every Fn shortcut. The Fn key stays.",
      layer: "fn",
      keys: factory.filter(([, e]) => !isFn(e)).map(([slot]) => [slot, [0, 0, 0, 0]]),
    });
  }
  for (const r of RECIPES) {
    if (!r.keys.every(([code]) => slots.has(code))) continue;
    out.push({ ...r, keys: r.keys.map(([code, entry]) => [slots.get(code)!, entry]) });
  }
  return out;
}
