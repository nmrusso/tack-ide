import { useState, type KeyboardEvent } from "react";
import { cn } from "@/shared/lib/utils";
import { Input } from "@/shared/ui/atoms/input";

interface CommitInputProps {
  /** For its label; a field without one takes `label`. */
  id?: string;
  label?: string;
  describedBy: string | undefined;
  /** The value as saved. */
  value: string;
  /**
   * Saves the text: resolves to why it was refused (translated), or `null` once saved. Called on
   * `Enter` or when the field loses the focus, only if the text changed.
   */
  onCommit: (text: string) => Promise<string | null>;
  /** Shows why the last commit was refused (`null` when it was saved). */
  onResult: (error: string | null) => void;
  /** Every keystroke (a live preview). */
  onDraft?: (text: string) => void;
  invalid: boolean;
  placeholder?: string;
  inputMode?: "numeric" | "decimal" | "text";
  className?: string;
}

/** A text field that saves on `Enter` or when it loses the focus. */
export function CommitInput({
  id,
  label,
  describedBy,
  value,
  onCommit,
  onResult,
  onDraft,
  invalid,
  placeholder,
  inputMode,
  className,
}: CommitInputProps) {
  const [text, setText] = useState(value);
  // A new saved value (this commit, a reset, another window) replaces what is typed.
  const [saved, setSaved] = useState(value);
  if (saved !== value) {
    setSaved(value);
    setText(value);
  }

  const commit = () => {
    if (text === value) {
      onResult(null);
      return;
    }
    void onCommit(text).then(onResult);
  };

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === "Enter") {
      event.preventDefault();
      commit();
    }
  };

  return (
    <Input
      id={id}
      aria-label={label}
      aria-describedby={describedBy}
      aria-invalid={invalid || undefined}
      value={text}
      placeholder={placeholder}
      inputMode={inputMode}
      spellCheck={false}
      onChange={(event) => {
        setText(event.target.value);
        onDraft?.(event.target.value);
      }}
      onBlur={commit}
      onKeyDown={onKeyDown}
      className={cn("h-8", className)}
    />
  );
}
