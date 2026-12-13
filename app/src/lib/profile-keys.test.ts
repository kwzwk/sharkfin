import { expect, it } from "vitest";
import { entryLabel } from "./hid-usages";

it("names the keys that switch to one profile", () => {
  expect([0, 1, 2, 3].map((n) => entryLabel([8, 0, 4, n], true))).toEqual([
    "Profile 1",
    "Profile 2",
    "Profile 3",
    "Profile 4",
  ]);
});
