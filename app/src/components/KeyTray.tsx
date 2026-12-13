// SPDX-License-Identifier: GPL-3.0-or-later
// Keys to drag onto the picture, one group at a time.
import { useState } from "react";
import { Chip, Strip } from "@/components/Page";
import { t } from "@/lib/i18n";
import { GROUPS } from "@/lib/hid-usages";
import { dragKey } from "@/lib/key-drag";

export default function KeyTray() {
  const [group, setGroup] = useState(GROUPS[0].name);
  const items = GROUPS.find((g) => g.name === group)?.items ?? [];
  return (
    <Strip className="space-y-2">
      <p className="text-xs text-muted-foreground">
        {t("Drag one of these onto a key to assign it. Drag a key on the board onto another to swap them.")}
      </p>
      <div className="flex flex-wrap gap-1">
        {GROUPS.map((g) => (
          <Chip key={g.name} on={g.name === group} onClick={() => setGroup(g.name)}>
            {t(g.name)}
          </Chip>
        ))}
      </div>
      <div className="flex flex-wrap gap-1">
        {items.map((item) => (
          <div
            key={item.label}
            draggable
            onDragStart={(e) => dragKey(e.dataTransfer, item)}
            className="keycap cursor-grab rounded-md px-2 py-1 font-mono text-xs active:cursor-grabbing"
            style={
              { "--key": "var(--key-base)", "--key-fg": "var(--key-legend)" } as React.CSSProperties
            }
          >
            {item.label}
          </div>
        ))}
      </div>
    </Strip>
  );
}
