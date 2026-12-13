import { describe, expect, it } from "vitest";
import { dragCap, dragKey, droppedCap, droppedKey, isCapDrag, isKeyDrag } from "./key-drag";

function transfer(): DataTransfer {
  const items = new Map<string, string>();
  return {
    setData: (type: string, value: string) => void items.set(type, value),
    getData: (type: string) => items.get(type) ?? "",
    get types() {
      return [...items.keys()];
    },
    effectAllowed: "none",
  } as unknown as DataTransfer;
}

describe("key drag", () => {
  it("carries a key to the drop", () => {
    const data = transfer();
    dragKey(data, { label: "A", entry: [0, 0, 4, 0] });
    expect(isKeyDrag(data)).toBe(true);
    expect(droppedKey(data)).toEqual({ label: "A", entry: [0, 0, 4, 0] });
  });

  it("refuses anything else", () => {
    const data = transfer();
    data.setData("text/plain", "A");
    expect(isKeyDrag(data)).toBe(false);
    expect(droppedKey(data)).toBeNull();
    data.setData("application/x-sharkfin-key", '{"label":"A","entry":[0,0,999,0]}');
    expect(droppedKey(data)).toBeNull();
  });

  it("carries a cap's slot, apart from tray keys", () => {
    const data = transfer();
    dragCap(data, 0);
    expect(isCapDrag(data)).toBe(true);
    expect(isKeyDrag(data)).toBe(false);
    expect(droppedCap(data)).toBe(0);
    expect(droppedCap(transfer())).toBeNull();
  });
});
