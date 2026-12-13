import { beforeEach, describe, expect, it, vi } from "vitest";
import { loadPattern, patternStore, storePattern } from "./paint-store";

beforeEach(() => {
  const items = new Map<string, string>();
  vi.stubGlobal("localStorage", {
    getItem: (k: string) => items.get(k) ?? null,
    setItem: (k: string, v: string) => void items.set(k, v),
  });
});

describe("paint store", () => {
  it("keeps one pattern a board", () => {
    storePattern("a", ["#000000", "#ffffff"]);
    expect(loadPattern("a", 2)).toEqual(["#000000", "#ffffff"]);
    expect(loadPattern("b", 2)).toBeNull();
  });

  it("keeps the old key for the unconnected canvas", () => {
    expect(patternStore("default")).toBe("sharkfin.perkey");
  });

  it("ignores a pattern of another size", () => {
    storePattern("a", ["#000000"]);
    expect(loadPattern("a", 2)).toBeNull();
  });
});
