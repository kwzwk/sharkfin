/** The paint pattern the app keeps for each board. The firmware can't report
 * per-key colour, so this copy is the only one there is to back up. */
const STORE = "sharkfin.perkey";

/** Slots in a pattern. */
export const PAINT_SLOTS = 128;

// "default" is the bucket used before a board is connected; it doubles as
// the pre-0.3.3 store, so an existing pattern carries over.
export function patternStore(board: string): string {
  return board === "default" ? STORE : `${STORE}.${board}`;
}

export function loadPattern(board: string, slots: number): string[] | null {
  try {
    const raw = localStorage.getItem(patternStore(board));
    if (raw) {
      const p = JSON.parse(raw);
      if (Array.isArray(p) && p.length === slots) return p;
    }
  } catch {
    // fall through
  }
  return null;
}

export function storePattern(board: string, pattern: string[]): void {
  try {
    localStorage.setItem(patternStore(board), JSON.stringify(pattern));
  } catch {
    // A full or blocked store loses the copy, not the restore.
  }
}
