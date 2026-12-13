/** Undo and redo for key changes, one history per board, profile and layer. */

export interface KeyChange {
  slot: number;
  before: number[];
  after: number[];
}

/** One step is every key changed together: one, or a whole preset. */
export interface KeyHistory {
  undo: KeyChange[][];
  redo: KeyChange[][];
}

const LIMIT = 50;

export const emptyHistory = (): KeyHistory => ({ undo: [], redo: [] });

const same = (a: number[] | undefined, b: number[]) =>
  !!a && a.length === b.length && b.every((v, i) => v === a[i]);

/** A new change drops whatever had been undone. Writing what the key already
 * does is not a change. */
export function record(h: KeyHistory, changes: KeyChange[]): KeyHistory {
  const real = changes.filter((c) => !same(c.before, c.after));
  if (!real.length) return h;
  return { undo: [...h.undo, real].slice(-LIMIT), redo: [] };
}

export type Direction = "undo" | "redo";

/** What to write to step one way, or null when there is nothing to step to.
 * `stale` means the key no longer holds what this history left there, so the
 * history describes a keymap that is gone. */
export function step(
  h: KeyHistory,
  direction: Direction,
  current: (slot: number) => number[] | undefined,
): { keys: [number, number[]][]; next: KeyHistory } | "stale" | null {
  const changes = h[direction][h[direction].length - 1];
  if (!changes) return null;
  const back = direction === "undo";
  if (changes.some((c) => !same(current(c.slot), back ? c.after : c.before))) return "stale";
  const next: KeyHistory = back
    ? { undo: h.undo.slice(0, -1), redo: [...h.redo, changes] }
    : { undo: [...h.undo, changes], redo: h.redo.slice(0, -1) };
  return { keys: changes.map((c) => [c.slot, back ? c.before : c.after]), next };
}

// Kept outside the page, so it survives a visit to another tab.
const histories = new Map<string, KeyHistory>();

export const historyFor = (key: string): KeyHistory => histories.get(key) ?? emptyHistory();

export function keepHistory(key: string, h: KeyHistory): void {
  histories.set(key, h);
}
