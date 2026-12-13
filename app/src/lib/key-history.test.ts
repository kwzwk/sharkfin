import { describe, expect, it } from "vitest";
import { emptyHistory, record, step, type KeyHistory } from "./key-history";

const a = [0, 0, 4, 0];
const b = [0, 0, 5, 0];
const changed: KeyHistory = record(emptyHistory(), [{ slot: 3, before: a, after: b }]);

describe("key history", () => {
  it("steps back and forward again", () => {
    const back = step(changed, "undo", () => b);
    expect(back).toMatchObject({ keys: [[3, a]] });
    if (!back || back === "stale") throw new Error("no step");
    expect(step(back.next, "redo", () => a)).toMatchObject({ keys: [[3, b]] });
  });

  it("has nothing to step to when empty", () => {
    expect(step(emptyHistory(), "undo", () => a)).toBeNull();
    expect(step(changed, "redo", () => b)).toBeNull();
  });

  it("notices a key changed by something else", () => {
    expect(step(changed, "undo", () => [0, 0, 9, 0])).toBe("stale");
  });

  it("ignores a write that changes nothing", () => {
    expect(record(changed, [{ slot: 1, before: a, after: a }])).toBe(changed);
  });

  it("drops the undone changes on a new one", () => {
    const back = step(changed, "undo", () => b);
    if (!back || back === "stale") throw new Error("no step");
    expect(record(back.next, [{ slot: 4, before: a, after: b }]).redo).toEqual([]);
  });

  it("steps a whole preset at once", () => {
    const both = record(emptyHistory(), [
      { slot: 1, before: a, after: b },
      { slot: 2, before: a, after: b },
    ]);
    expect(step(both, "undo", () => b)).toMatchObject({ keys: [[1, a], [2, a]] });
    expect(step(both, "undo", (slot) => (slot === 1 ? b : a))).toBe("stale");
  });
});
