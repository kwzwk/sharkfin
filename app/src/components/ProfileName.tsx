// SPDX-License-Identifier: GPL-3.0-or-later
// A pencil beside the profile picker that turns into a name field.
import { useState } from "react";
import { Pencil } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { t } from "@/lib/i18n";
import { NAME_LIMIT } from "@/lib/profile-names";

interface Props {
  name: string;
  placeholder: string;
  onRename: (name: string) => void;
}

export default function ProfileName({ name, placeholder, onRename }: Props) {
  const [draft, setDraft] = useState<string | null>(null);
  if (draft === null) {
    return (
      <Button size="sm" variant="ghost" aria-label={t("Rename profile")} title={t("Rename profile")} onClick={() => setDraft(name)}>
        <Pencil className="h-3.5 w-3.5" />
      </Button>
    );
  }
  const done = () => {
    onRename(draft);
    setDraft(null);
  };
  return (
    <Input
      autoFocus
      className="h-8 w-36"
      value={draft}
      maxLength={NAME_LIMIT}
      placeholder={placeholder}
      aria-label={t("Rename profile")}
      onChange={(e) => setDraft(e.target.value)}
      onBlur={done}
      onKeyDown={(e) => {
        if (e.key === "Enter") done();
        if (e.key === "Escape") setDraft(null);
      }}
    />
  );
}
