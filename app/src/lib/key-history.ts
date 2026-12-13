/** Undo and redo for key changes, one history per board, profile and layer. */

export interface KeyChange {
  slot: number;
  before: number[];
  after: number[];
}

export interface KeyHistory {
  undo: KeyChange[];
  redo: KeyChange[];
}

const LIMIT = 50;

export const emptyHistory = (): KeyHistory => ({ undo: [], redo: [] });

const same = (a: number[] | undefined, b: number[]) =>
  !!a && a.length === b.length && b.every((v, i) => v === a[i]);

/** A new change drops whatever had been undone. Writing what the key already
 * does is not a change. */
export function record(h: KeyHistory, change: KeyChange): KeyHistory {
  if (same(change.before, change.after)) return h;
  return { undo: [...h.undo, change].slice(-LIMIT), redo: [] };
}

export type Direction = "undo" | "redo";

/** What to write to step one way, or null when there is nothing to step to.
 * `stale` means the key no longer holds what this history left there, so the
 * history describes a keymap that is gone. */
export function step(
  h: KeyHistory,
  direction: Direction,
  current: (slot: number) => number[] | undefined,
): { slot: number; entry: number[]; next: KeyHistory } | "stale" | null {
  const change = h[direction][h[direction].length - 1];
  if (!change) return null;
  const [from, to] =
    direction === "undo" ? [change.after, change.before] : [change.before, change.after];
  if (!same(current(change.slot), from)) return "stale";
  const next: KeyHistory =
    direction === "undo"
      ? { undo: h.undo.slice(0, -1), redo: [...h.redo, change] }
      : { undo: [...h.undo, change], redo: h.redo.slice(0, -1) };
  return { slot: change.slot, entry: to, next };
}

// Kept outside the page, so it survives a visit to another tab.
const histories = new Map<string, KeyHistory>();

export const historyFor = (key: string): KeyHistory => histories.get(key) ?? emptyHistory();

export function keepHistory(key: string, h: KeyHistory): void {
  histories.set(key, h);
}
