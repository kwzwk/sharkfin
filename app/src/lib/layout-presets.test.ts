import { describe, expect, it } from "vitest";
import { presetsFor } from "./layout-presets";
import type { LayoutKey } from "./layout-loader";
// The keys of a 60% board the presets ask for, each on its own slot.
const codes = [
  ..."1234567890".split("").map((c) => `Digit${c}`),
  ..."ABCDEFGHIJKLMNOPQRSTUVWXYZ".split("").map((c) => `Key${c}`),
  "Minus", "Equal", "BracketLeft", "BracketRight", "Semicolon", "Quote",
  "Comma", "Period", "Slash", "CapsLock", "MetaLeft",
  "Escape", "Backspace", "Backslash", "Tab",
];
const layout = {
  keys: codes.map((code, matrixIndex) => ({ code, matrixIndex, matrixEntry: [0, 0, 4, 0] })) as unknown as LayoutKey[],
};
const byId = (id: string) => presetsFor(layout).find((p) => p.id === id)!;
const slot = (code: string) => layout.keys.find((k) => k.code === code)!.matrixIndex!;

describe("layout presets", () => {
  it("offers every preset on a 60% board", () => {
    expect(presetsFor(layout)).toHaveLength(12);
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

  it("puts each maker's keys where the maker has them", () => {
    const of = (id: string, code: string) => byId(id).keys.find(([s]) => s === slot(code))?.[1];
    expect(of("ducky", "BracketRight")).toEqual([0, 0, 70, 0]); // PrtSc
    expect(of("ducky", "KeyW")).toEqual([0, 0, 82, 0]); // up, as on I
    expect(of("poker", "KeyP")).toEqual([0, 0, 70, 0]); // PrtSc
    expect(of("hhkb", "Slash")).toEqual([0, 0, 81, 0]); // down
  });

  it("names each key once", () => {
    for (const p of presetsFor(layout)) {
      expect(new Set(p.keys.map(([s]) => s)).size).toBe(p.keys.length);
    }
  });

  it("empties the Fn layer but for the Fn key", () => {
    const fn = { code: "Fn", matrixIndex: 99, matrixEntry: [10, 1, 0, 0] } as unknown as LayoutKey;
    const empty = presetsFor({ keys: [...layout.keys, fn] }).find((p) => p.id === "fn-empty")!;
    expect(empty.layer).toBe("fn");
    expect(empty.keys.map(([s]) => s)).toEqual(layout.keys.map((k) => k.matrixIndex));
    expect(empty.keys.every(([, e]) => e.every((b) => b === 0))).toBe(true);
    expect(presetsFor(layout).map((p) => p.id)).not.toContain("fn-empty");
  });

  it("leaves out a preset the board lacks a key for", () => {
    const small = { keys: layout.keys.filter((k) => k.code !== "CapsLock") };
    expect(presetsFor(small).map((p) => p.id)).not.toContain("caps-ctrl");
  });
});
