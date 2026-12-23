import { useEffect } from "react";
import { useSubscription } from "@/shared/hooks/useSubscription";
import { useShortcutHandler } from "@/shared/shortcuts";
import * as api from "../../adapters/documentsApi";
import { showDocumentsTab } from "../actions/documentActions";
import { useDocumentsStore } from "../stores/documentsStore";

/** Follows `documents-changed` for every session. */
export function useDocumentsEvents(): void {
  useSubscription(() =>
    api.onDocumentsChanged((change) => {
      useDocumentsStore.getState().apply(change);
    }),
  );
}

/** App-level wiring of the sessions' documents: their events, the shortcut of their tab and the home folder. Mount once, at the app's root. */
export function useDocuments(): void {
  useDocumentsEvents();
  useShortcutHandler("documents.show", showDocumentsTab);
  useEffect(() => {
    api.homeFolder().then(
      (home) => {
        if (home) useDocumentsStore.setState({ home });
      },
      (error: unknown) => {
        console.warn("the home folder is not known", error);
      },
    );
  }, []);
}
