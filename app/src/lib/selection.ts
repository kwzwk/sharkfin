/** Picking several keys on the board. */

/** Ctrl, Cmd or Shift click adds a key or takes it out. A plain click
 * starts over with that key alone. `current` is the single key already
 * selected, so a first modified click makes a pair. */
export function togglePick(
  picked: number[],
  current: number | null,
  slot: number,
): number[] {
  const base = picked.length ? picked : current === null ? [] : [current];
  return base.includes(slot) ? base.filter((s) => s !== slot) : [...base, slot];
}

const WASD = ["KeyW", "KeyA", "KeyS", "KeyD"];

export function wasdSlots(keys: { code: string; matrixIndex: number | null }[]): number[] {
  return WASD.flatMap((code) => {
    const slot = keys.find((k) => k.code === code)?.matrixIndex;
    return slot === null || slot === undefined ? [] : [slot];
  });
}
