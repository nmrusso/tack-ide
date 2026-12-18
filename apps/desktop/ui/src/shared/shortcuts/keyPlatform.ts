/**
 * The keyboard convention the app's keys follow, decided once for the whole app:
 * - `mac`: the app's own keys use ⌘ where Linux uses Ctrl (⌘ never reaches a terminal, Ctrl is the
 *   shell's), ⌘<digit> where Linux uses Alt+<digit> (Option types characters on a Mac), and hints show the
 *   Mac's symbols (⌃ ⌥ ⇧ ⌘);
 * - `pc`: Linux (and any other system): Ctrl, and hints in words.
 *
 * The composition root sets it at startup (`setKeyPlatform`, from `shared/adapters/hostKeyPlatform`);
 * nothing else asks the system.
 */
export type KeyPlatform = "mac" | "pc";

let current: KeyPlatform = "pc";

/** The platform the app's keys follow now. */
export function keyPlatform(): KeyPlatform {
  return current;
}

/** Only the registry's `setKeyPlatform` calls it: it also re-renders what shows a binding. */
export function assignKeyPlatform(platform: KeyPlatform): void {
  current = platform;
}
