import { useCallback, useState } from "react";

export interface FieldErrors<Field extends string> {
  /** Why each field's last change was refused; a field that saved has none. */
  errors: Partial<Record<Field, string>>;
  /** The result handler of `field`: a refusal (translated) to show, or `null` once it saved. */
  setError: (field: Field) => (error: string | null) => void;
}

/** One refusal per field of a form whose fields save on their own (settings pages). */
export function useFieldErrors<Field extends string>(): FieldErrors<Field> {
  const [errors, setErrors] = useState<Partial<Record<Field, string>>>({});
  const setError = useCallback(
    (field: Field) => (error: string | null) => {
      setErrors((current) =>
        (current[field] ?? null) === error ? current : { ...current, [field]: error ?? undefined },
      );
    },
    [],
  );
  return { errors, setError };
}
