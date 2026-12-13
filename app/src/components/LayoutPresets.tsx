// SPDX-License-Identifier: GPL-3.0-or-later
// Ready-made layouts, and a slot for each profile's layers to drop them on.
// Clicking a preset and then a slot does the same, for touch screens.
import { useState } from "react";
import { Strip } from "@/components/Page";
import { t } from "@/lib/i18n";
import type { LayerName, Preset } from "@/lib/layout-presets";

const TYPE = "application/x-sharkfin-preset";

interface Props {
  presets: Preset[];
  profiles: number;
  profileLabel: (profile: number) => string;
  disabled: boolean;
  onApply: (preset: Preset, profile: number, layer: LayerName) => void;
}

export default function LayoutPresets({ presets, profiles, profileLabel, disabled, onApply }: Props) {
  const [picked, setPicked] = useState<string | null>(null);
  const [dragged, setDragged] = useState<string | null>(null);
  const [over, setOver] = useState<string | null>(null);
  const active = presets.find((p) => p.id === (dragged ?? picked));

  const drop = (preset: Preset | undefined, profile: number, layer: LayerName) => {
    setOver(null);
    setDragged(null);
    setPicked(null);
    if (preset && preset.layer === layer && !disabled) onApply(preset, profile, layer);
  };

  return (
    <Strip className="space-y-3">
      <p className="text-xs text-muted-foreground">
        {t("Drag a layout onto a profile, or click the layout and then the profile.")}
      </p>
      <div className="grid gap-2 sm:grid-cols-3">
        {presets.map((p) => (
          <button
            key={p.id}
            type="button"
            draggable={!disabled}
            aria-pressed={picked === p.id}
            onClick={() => setPicked((id) => (id === p.id ? null : p.id))}
            onDragStart={(e) => {
              e.dataTransfer.setData(TYPE, p.id);
              e.dataTransfer.effectAllowed = "copy";
              setDragged(p.id);
            }}
            onDragEnd={() => setDragged(null)}
            className={`cursor-grab rounded-md border p-2 text-left active:cursor-grabbing ${picked === p.id ? "border-ring" : ""}`}
          >
            <span className="flex justify-between gap-2 text-sm font-medium">
              {t(p.name)}
              <span className="text-xs text-muted-foreground">
                {p.layer === "fn" ? t("Fn layer") : t("Base")}
              </span>
            </span>
            <span className="block text-xs text-muted-foreground">{t(p.hint)}</span>
          </button>
        ))}
      </div>
      {/* One column per profile, its base layer over its Fn layer. */}
      <div className="grid grid-cols-2 gap-2 sm:grid-cols-4">
        {Array.from({ length: profiles }, (_, profile) => (
          <div key={profile} className="flex flex-col gap-2">
            {(["base", "fn"] as const).map((layer) => {
              const id = `${profile}:${layer}`;
              const fits = !!active && active.layer === layer;
              return (
                <button
                  key={id}
                  type="button"
                  data-target={id}
                  disabled={disabled || !fits}
                  onClick={() => drop(active, profile, layer)}
                  onDragOver={(e) => {
                    if (!fits || disabled || !e.dataTransfer.types.includes(TYPE)) return;
                    e.preventDefault();
                    setOver(id);
                  }}
                  onDragLeave={() => setOver((o) => (o === id ? null : o))}
                  onDrop={(e) => {
                    e.preventDefault();
                    const name = e.dataTransfer.getData(TYPE);
                    drop(presets.find((p) => p.id === name), profile, layer);
                  }}
                  className={`rounded-md border border-dashed px-3 py-2 text-xs ${over === id ? "border-ring bg-accent" : ""} ${fits ? "" : "opacity-50"}`}
                >
                  {profileLabel(profile)} · {layer === "fn" ? t("Fn layer") : t("Base")}
                </button>
              );
            })}
          </div>
        ))}
      </div>
    </Strip>
  );
}
