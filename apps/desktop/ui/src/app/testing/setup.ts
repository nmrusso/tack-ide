import { afterEach, beforeEach } from "vitest";
import { resources } from "@/app/i18n/resources";
import { i18n, initI18n } from "@/shared/i18n";

// Runs before `shared/testing/setup.ts` (vite.config.ts): every test starts in English with the
// catalogs the app assembles. Hooks run as a stack, so the language goes back to English after the
// shared setup has unmounted the test's components.
beforeEach(async () => {
  await initI18n("en", resources);
});

afterEach(async () => {
  await i18n.changeLanguage("en");
});
