import type { ComponentProps, KeyboardEvent } from "react";

/**
 * A form's `keydown`: Enter on a radio submits (without choosing), as it would from a text field;
 * with `checkboxes`, Enter on a checkbox does too (without toggling). Other targets keep their own
 * Enter (a button presses, a select opens, a checkbox does nothing).
 */
function submitOnEnter(submit: () => void, checkboxes: boolean) {
  return (event: KeyboardEvent<HTMLFormElement>) => {
    if (event.key !== "Enter" || event.nativeEvent.isComposing) return;
    const { target } = event;
    if (!(target instanceof Element)) return;
    const role = target.getAttribute("role");
    if (role !== "radio" && !(checkboxes && role === "checkbox")) return;
    event.preventDefault();
    submit();
  };
}

export interface DialogFormProps extends Omit<ComponentProps<"form">, "onSubmit" | "onKeyDown"> {
  /** The form is sent: the submit button, Enter in a text field, on a radio, or (`checkboxesSubmit`) on a checkbox. */
  onSubmit: () => void;
  /** Enter on one of its checkboxes submits too (by default it does nothing there). */
  checkboxesSubmit?: boolean;
}

/** A dialog's form: Enter submits from anywhere in it (`submitOnEnter`); the page never reloads. */
export function DialogForm({ onSubmit, checkboxesSubmit = false, ...props }: DialogFormProps) {
  return (
    <form
      {...props}
      onSubmit={(event) => {
        event.preventDefault();
        onSubmit();
      }}
      onKeyDown={submitOnEnter(onSubmit, checkboxesSubmit)}
    />
  );
}
