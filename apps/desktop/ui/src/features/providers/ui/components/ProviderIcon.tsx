import { Asterisk, SquareTerminal } from "lucide-react";
import type { ProviderKindView } from "@/bindings";
import { cn } from "@/shared/lib/utils";

/** Fixed icon per provider (decorative: the provider's name is always next to it). */
export function ProviderIcon({ provider, className }: { provider: ProviderKindView; className?: string }) {
  const Icon = provider === "claude" ? Asterisk : SquareTerminal;
  return (
    <Icon
      aria-hidden
      data-provider={provider}
      className={cn("size-3.5 shrink-0", provider === "claude" ? "text-provider-claude" : "text-provider-codex", className)}
    />
  );
}
