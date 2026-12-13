/** Names for the onboard profiles. The keyboard has nowhere to keep them, so
 * they stay on this computer, one list per board model. */
import { useCallback, useEffect, useState } from "react";
import { t } from "@/lib/i18n";

export const NAME_LIMIT = 24;

const storageKey = (deviceId: number) => `sharkfin.profile-names.${deviceId}`;

export function loadNames(deviceId: number): string[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(storageKey(deviceId)) ?? "[]");
    return Array.isArray(raw) ? raw.map((n) => (typeof n === "string" ? n : "")) : [];
  } catch {
    return [];
  }
}

/** The list with one name changed. An empty name goes back to the number. */
export function withName(names: string[], profile: number, name: string): string[] {
  const next = Array.from({ length: Math.max(names.length, profile + 1) }, (_, i) => names[i] ?? "");
  next[profile] = name.trim().slice(0, NAME_LIMIT);
  return next;
}

export const profileLabel = (names: string[], profile: number): string =>
  names[profile] || t("Profile {n}", { n: profile + 1 });

export function useProfileNames(deviceId: number | undefined) {
  const [names, setNames] = useState<string[]>([]);
  useEffect(() => {
    setNames(deviceId === undefined ? [] : loadNames(deviceId));
  }, [deviceId]);
  const rename = useCallback(
    (profile: number, name: string) => {
      if (deviceId === undefined) return;
      const next = withName(loadNames(deviceId), profile, name);
      setNames(next);
      try {
        localStorage.setItem(storageKey(deviceId), JSON.stringify(next));
      } catch {
        // Storage can be off. The name then lasts until the page closes.
      }
    },
    [deviceId],
  );
  return { label: (profile: number) => profileLabel(names, profile), names, rename };
}
