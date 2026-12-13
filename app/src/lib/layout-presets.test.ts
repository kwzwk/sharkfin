import { describe, expect, it } from "vitest";
import { presetsFor } from "./layout-presets";
import type { LayoutKey } from "./layout-loader";
// The keys of a 60% board the presets ask for, each on its own slot.
const codes = [
  ..."1234567890".split("").map((c) => `Digit${c}`),
  ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("").map((c) => `Key${c}`),
  "Minus", "Equal", "BracketLeft", "BracketRight", "Semicolon", "Quote",
  "Comma", "Period", "Slash", "CapsLock", "MetaLeft",
];
const layout = {
  keys: codes.map((code, matrixIndex) => ({ code, matrixIndex, matrixEntry: [0, 0, 4, 0] })) as unknown as LayoutKey[],
};
const byId = (id: string) => presetsFor(layout).find((p) => p.id === id)!;
const slot = (code: string) => layout.keys.find((k) => k.code === code)!.matrixIndex!;

describe("layout presets", () => {
  it("offers every preset on a 60% board", () => {
    expect(presetsFor(layout)).toHaveLength(9);
  });

  it("maps an alphabet by position", () => {
    const of = (id: string, code: string) =>
      byId(id).keys.find(([s]) => s === slot(code))![1][2];
    expect(of("colemak", "KeyE")).toBe(9); // F
    expect(of("colemak", "KeyN")).toBe(14); // K
    expect(of("dvorak", "KeyQ")).toBe(52); // '
    expect(of("dvorak", "Slash")).toBe(29); // Z
  });

  it("moves the same keys in both alphabets", () => {
    const slots = (id: string) => byId(id).keys.map(([s]) => s);
    expect(slots("colemak")).toEqual(slots("dvorak"));
    for (const id of ["colemak", "dvorak"]) {
      expect(new Set(byId(id).keys.map(([, e]) => e[2])).size).toBe(35);
    }
  });

  it("leaves out a preset the board lacks a key for", () => {
    const small = { keys: layout.keys.filter((k) => k.code !== "CapsLock") };
    expect(presetsFor(small).map((p) => p.id)).not.toContain("caps-ctrl");
  });
});
