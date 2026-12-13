import { describe, expect, it } from "vitest";
import { togglePick, wasdSlots } from "./selection";

describe("togglePick", () => {
  it("makes a pair from the selected key and the clicked one", () => {
    expect(togglePick([], 3, 5)).toEqual([3, 5]);
  });

  it("takes a picked key out again", () => {
    expect(togglePick([3, 5], null, 3)).toEqual([5]);
    expect(togglePick([], 3, 3)).toEqual([]);
  });
});

describe("wasdSlots", () => {
  it("finds the four keys and skips what a board lacks", () => {
    const keys = [
      { code: "KeyS", matrixIndex: 2 },
      { code: "KeyW", matrixIndex: 1 },
      { code: "KeyA", matrixIndex: null },
    ];
    expect(wasdSlots(keys)).toEqual([1, 2]);
  });
});
