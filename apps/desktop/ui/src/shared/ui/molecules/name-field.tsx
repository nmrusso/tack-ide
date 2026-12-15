import { useId, type Ref } from "react";
import { Input } from "@/shared/ui/atoms/input";
import { Label } from "@/shared/ui/atoms/label";

export interface NameFieldProps {
  label: string;
  value: string;
  onValueChange: (value: string) => void;
  /** The name was refused: the field points at `errorId` (an `ErrorLine`). */
  invalid?: boolean;
  errorId?: string;
  placeholder?: string;
  inputRef?: Ref<HTMLInputElement>;
  /** Monospaced, for a name that is code (a branch). */
  monospace?: boolean;
}

/** A labelled text field for a name (a session, a set, a worktree). */
export function NameField({
  label,
  value,
  onValueChange,
  invalid = false,
  errorId,
  placeholder,
  inputRef,
  monospace = false,
}: NameFieldProps) {
  const id = useId();
  return (
    <div className="grid gap-2">
      <Label htmlFor={id}>{label}</Label>
      <Input
        ref={inputRef}
        id={id}
        value={value}
        placeholder={placeholder}
        className={monospace ? "font-mono" : undefined}
        aria-invalid={invalid ? true : undefined}
        aria-describedby={invalid ? errorId : undefined}
        onChange={(event) => {
          onValueChange(event.target.value);
        }}
      />
    </div>
  );
}
