import { describe, expect, it, vi } from "vitest";
import { NAME_LIMIT, profileLabel, withName } from "./profile-names";

vi.mock("@/lib/i18n", () => ({
  t: (s: string, v?: { n: number }) => s.replace("{n}", String(v?.n)),
}));

describe("profile names", () => {
  it("names one profile and leaves the rest numbered", () => {
    const names = withName([], 2, "  Gaming ");
    expect(names).toEqual(["", "", "Gaming"]);
    expect(profileLabel(names, 2)).toBe("Gaming");
    expect(profileLabel(names, 0)).toBe("Profile 1");
  });

  it("goes back to the number when cleared", () => {
    expect(profileLabel(withName(["Work"], 0, " "), 0)).toBe("Profile 1");
  });

  it("keeps a name short", () => {
    expect(withName([], 0, "x".repeat(99))[0]).toHaveLength(NAME_LIMIT);
  });
});
