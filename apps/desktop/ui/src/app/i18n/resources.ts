/**
 * The translation resources: every module's catalog mounted under its name (TECHNICAL.md §5). Each
 * feature owns `<feature>/i18n/{en,es}.ts`, its Spanish typed from its English, and exposes both
 * through its `i18n.ts` entry; `shared` brings `common` and `shortcuts`. The English resource types
 * i18next (`i18next.d.ts`), so an unknown key fails to compile.
 */
import { agentsTranslations } from "@/features/agents/i18n";
import { assistTranslations } from "@/features/assist/i18n";
import { catalogTranslations } from "@/features/catalog/i18n";
import { changesTranslations } from "@/features/changes/i18n";
import { documentsTranslations } from "@/features/documents/i18n";
import { filesTranslations } from "@/features/files/i18n";
import { inboxTranslations } from "@/features/inbox/i18n";
import { languageTranslations } from "@/features/language/i18n";
import { layoutTranslations } from "@/features/layout/i18n";
import { projectsTranslations } from "@/features/projects/i18n";
import { providersTranslations } from "@/features/providers/i18n";
import { pullsTranslations } from "@/features/pulls/i18n";
import { resourcesTranslations } from "@/features/resources/i18n";
import { reviewsTranslations } from "@/features/reviews/i18n";
import { runsTranslations } from "@/features/runs/i18n";
import { sessionsTranslations } from "@/features/sessions/i18n";
import { sessionSetsTranslations } from "@/features/session-sets/i18n";
import { sessionStatusTranslations } from "@/features/session-status/i18n";
import { settingsTranslations } from "@/features/settings/i18n";
import { commonTranslations, type SupportedLanguage, type Translated } from "@/shared/i18n";
import { shortcutsTranslations } from "@/shared/shortcuts/i18n";
import { storageTranslations } from "@/features/storage/i18n";
import { terminalsTranslations } from "@/features/terminals/i18n";
import { updatesTranslations } from "@/features/updates/i18n";
import { workbenchTranslations } from "@/features/workbench/i18n";
import { workflowsTranslations } from "@/features/workflows/i18n";

const appEn = {
  name: "Tack IDE",
  /** The whole window, when it could not be drawn. */
  failed: {
    title: "The window could not be shown",
    body: "Your sessions are still running. Try again, or start with the side panel as it comes by default if it keeps failing.",
    bodyDiff: "Try again, or close this window and open the diff again.",
    startOver: "Start with the default side panel",
  },
} as const;
const appEs: Translated<typeof appEn> = {
  name: "Tack IDE",
  failed: {
    title: "No se pudo mostrar la ventana",
    body: "Tus sesiones siguen en marcha. Reintenta o, si vuelve a fallar, empieza con el panel lateral predeterminado.",
    bodyDiff: "Reintenta o cierra esta ventana y vuelve a abrir el diff.",
    startOver: "Empezar con el panel lateral predeterminado",
  },
};

/** Every catalog by the name it is mounted under (a feature's name, camelCase). */
export const catalogs = {
  app: { en: appEn, es: appEs },
  common: commonTranslations,
  shortcuts: shortcutsTranslations,
  layout: layoutTranslations,
  projects: projectsTranslations,
  sessions: sessionsTranslations,
  sessionStatus: sessionStatusTranslations,
  sessionSets: sessionSetsTranslations,
  storage: storageTranslations,
  agents: agentsTranslations,
  inbox: inboxTranslations,
  resources: resourcesTranslations,
  documents: documentsTranslations,
  files: filesTranslations,
  changes: changesTranslations,
  reviews: reviewsTranslations,
  assist: assistTranslations,
  language: languageTranslations,
  workflows: workflowsTranslations,
  settings: settingsTranslations,
  providers: providersTranslations,
  updates: updatesTranslations,
  pulls: pullsTranslations,
  catalog: catalogTranslations,
  runs: runsTranslations,
  terminals: terminalsTranslations,
  workbench: workbenchTranslations,
} as const;

type Catalogs = typeof catalogs;
type InLanguage<L extends SupportedLanguage> = { readonly [Name in keyof Catalogs]: Catalogs[Name][L] };

function inLanguage<L extends SupportedLanguage>(language: L): InLanguage<L> {
  return Object.fromEntries(
    Object.entries(catalogs).map(([name, catalog]) => [name, catalog[language]]),
  ) as InLanguage<L>;
}

export const en = inLanguage("en");
const es: Translated<typeof en> = inLanguage("es");

export const resources = { en, es } as const;
