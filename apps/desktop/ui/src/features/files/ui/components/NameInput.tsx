import { useRef, useState } from "react";
import { InlineEditInput } from "@/shared/ui/atoms/inline-edit-input";

interface NameInputProps {
  /** Accessible label (what the name is for). */
  label: string;
  initial?: string;
  onCommit: (name: string) => void;
  onCancel: () => void;
}

/** The part of a file name before its extension (`main.test.ts` → `main`), selected when renaming. */
function stemLength(name: string): number {
  const dot = name.indexOf(".", 1);
  return dot > 0 ? dot : name.length;
}

/** `F2` while naming stays in the field (it would start another rename in the tree). */
const KEPT_KEYS = ["F2"] as const;

/**
 * Inline name editor of the tree (new file, new folder, rename). `Enter` commits, `Esc` cancels,
 * leaving it commits a changed, non-empty name and cancels otherwise. It ends once.
 */
export function NameInput({ label, initial = "", onCommit, onCancel }: NameInputProps) {
  const [value, setValue] = useState(initial);
  const done = useRef(false);

  const finish = (commit: boolean) => {
    if (done.current) return;
    done.current = true;
    const name = value.trim();
    if (commit && name && name !== initial) onCommit(name);
    else onCancel();
  };

  return (
    <InlineEditInput
      label={label}
      value={value}
      onValueChange={setValue}
      // Deferred: when it opens from the context menu, the menu still holds the focus for this commit.
      deferFocus
      selectEnd={stemLength(initial)}
      stopKeys={KEPT_KEYS}
      onSubmit={() => {
        finish(true);
      }}
      onCancel={() => {
        finish(false);
      }}
      onLeave={() => {
        finish(true);
      }}
      onClick={(event) => {
        event.stopPropagation();
      }}
      className="h-5 flex-1 text-xs"
    />
  );
}
