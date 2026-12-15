import { BookOpen, Bot, MessageSquareText, Sparkles, SquareSlash, type LucideIcon } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { CatalogItemKind } from "@/features/catalog/domain/types";
import { LabeledIcon } from "@/shared/ui/atoms/labeled-icon";

const ICONS: Record<CatalogItemKind, LucideIcon> = {
  skill: Sparkles,
  command: SquareSlash,
  agent: Bot,
  prompt: MessageSquareText,
  instructions: BookOpen,
};

/** An item's kind as an icon, named for screen readers and on hover ("Skill", "Command"…). */
export function CatalogKindIcon({ kind, className }: { kind: CatalogItemKind; className?: string }) {
  const { t } = useTranslation();
  const Icon = ICONS[kind];
  const label = t(`catalog.kind.${kind}`);
  return (
    <LabeledIcon label={label} tone="muted" className={className}>
      <Icon aria-hidden className="size-3.5" />
    </LabeledIcon>
  );
}
