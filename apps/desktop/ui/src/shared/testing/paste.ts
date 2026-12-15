import type userEvent from "@testing-library/user-event";

/**
 * Clicks `element` and pastes `text` at its caret, as `user.type` would leave it but in one input
 * event: typing renders the whole tree once per character, which is most of a form test's time and
 * what makes it time out on a loaded machine. Text is literal (`{` and `[` are not key names; a
 * textarea keeps `\n`). Use `user.type` when the keystrokes themselves are what the test checks.
 */
export async function paste(user: ReturnType<typeof userEvent.setup>, element: Element, text: string): Promise<void> {
  await user.click(element);
  await user.paste(text);
}
