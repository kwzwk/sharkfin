import { describe, expect, it } from "vitest";
import { emptyHistory, record, step, type KeyHistory } from "./key-history";

const a = [0, 0, 4, 0];
const b = [0, 0, 5, 0];
const changed: KeyHistory = record(emptyHistory(), { slot: 3, before: a, after: b });

describe("key history", () => {
  it("steps back and forward again", () => {
    const back = step(changed, "undo", () => b);
    expect(back).toMatchObject({ slot: 3, entry: a });
    if (!back || back === "stale") throw new Error("no step");
    expect(step(back.next, "redo", () => a)).toMatchObject({ slot: 3, entry: b });
  });

  it("has nothing to step to when empty", () => {
    expect(step(emptyHistory(), "undo", () => a)).toBeNull();
    expect(step(changed, "redo", () => b)).toBeNull();
  });

  it("notices a key changed by something else", () => {
    expect(step(changed, "undo", () => [0, 0, 9, 0])).toBe("stale");
  });

  it("ignores a write that changes nothing", () => {
    expect(record(changed, { slot: 1, before: a, after: a })).toBe(changed);
  });

  it("drops the undone changes on a new one", () => {
    const back = step(changed, "undo", () => b);
    if (!back || back === "stale") throw new Error("no step");
    expect(record(back.next, { slot: 4, before: a, after: b }).redo).toEqual([]);
  });
});
