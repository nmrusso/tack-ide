import { useTranslation } from "react-i18next";
import type { SessionView } from "../../domain/types";
import { sessionLabel } from "../i18n/sessionText";

/** The session's name in the UI language (see `sessionLabel`), following language changes. */
export function useSessionLabel(session: SessionView): string {
  const { t } = useTranslation();
  return sessionLabel(t, session);
}
