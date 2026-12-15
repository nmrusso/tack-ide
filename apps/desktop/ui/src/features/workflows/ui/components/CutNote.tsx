import { Info } from "lucide-react";
import type { ReactNode } from "react";
import { Notice } from "@/shared/ui/molecules/notice";

/** Says that something was left out of what is shown, because there is too much. */
export function CutNote({ children }: { children: ReactNode }) {
  return (
    <Notice role="note" layout="inline" icon={Info}>
      <span className="min-w-0 break-words">{children}</span>
    </Notice>
  );
}
