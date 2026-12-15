import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { selectUiLanguage, useAppSettingsStore } from "@/features/settings";
import { initI18n, resolveLanguage } from "@/shared/i18n";
import { DiffWindow, isDiffWindow } from "@/features/changes";
import { CHANGES_SLOTS } from "@/features/workbench";
import { renderErrorLog } from "@/shared/adapters/renderErrorLog";
import { resources } from "./i18n/resources";
import { AppBoundary } from "./AppBoundary";
import { App } from "./App";
import "../index.css";

const root = document.getElementById("root");
if (!root) throw new Error("#root element missing");

// The saved language is read before the first render, so the UI never shows in another one first.
async function start(target: HTMLElement): Promise<void> {
  await useAppSettingsStore.getState().load();
  await initI18n(resolveLanguage(selectUiLanguage(useAppSettingsStore.getState())), resources);
  // The popped-out diff's window (`#diff-window`) loads the same UI and shows only the diff.
  const isDiff = isDiffWindow();
  createRoot(target, renderErrorLog).render(
    <StrictMode>
      <AppBoundary isDiff={isDiff}>{isDiff ? <DiffWindow slots={CHANGES_SLOTS} /> : <App />}</AppBoundary>
    </StrictMode>,
  );
}

void start(root);
