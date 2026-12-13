/** What can be dragged onto a cap: a key from the tray, or another cap. */
import type { Assignable } from "@/lib/hid-usages";

const TYPE = "application/x-sharkfin-key";

export function dragKey(data: DataTransfer, key: Assignable): void {
  data.setData(TYPE, JSON.stringify(key));
  data.effectAllowed = "copy";
}

const CAP = "application/x-sharkfin-slot";

export function dragCap(data: DataTransfer, slot: number): void {
  data.setData(CAP, String(slot));
  data.effectAllowed = "move";
}

export const isCapDrag = (data: DataTransfer): boolean => data.types.includes(CAP);

/** The slot of the dropped cap, or null for anything that is not one. */
export function droppedCap(data: DataTransfer): number | null {
  const raw = data.getData(CAP);
  const slot = Number(raw);
  return raw !== "" && Number.isInteger(slot) && slot >= 0 && slot < 128 ? slot : null;
}

export const isKeyDrag = (data: DataTransfer): boolean => data.types.includes(TYPE);

/** The dropped key, or null for anything that is not one. */
export function droppedKey(data: DataTransfer): Assignable | null {
  try {
    const key = JSON.parse(data.getData(TYPE)) as Assignable;
    const byte = (v: unknown) => Number.isInteger(v) && (v as number) >= 0 && (v as number) <= 255;
    return typeof key.label === "string" && key.entry?.length === 4 && key.entry.every(byte)
      ? key
      : null;
  } catch {
    return null;
  }
}
