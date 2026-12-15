# m14-artifacts-setup — tests

| Scenario | Test file |
|---|---|
| Settings → Artifacts opens from the panel's "Change"/"Set up…" on the Artifacts page; banner per source (detected, app, repo, off, none) | `apps/desktop/ui/src/workflows/components/ArtifactsSettingsPage.test.tsx`, `ArtifactsPanel.test.tsx` |
| Pick a preset and save it in the app | `ArtifactsSettingsPage.test.tsx` ("saves a preset in the app"), `workflowSetupStore.test.ts` |
| Custom form: artifacts add/remove/reorder, label, path, glob, kind, markers; ticket regex + URL; feature dir + rule; save | `ArtifactsSettingsPage.test.tsx` ("edits a Custom profile…"), `setup/profileForm.test.ts` |
| Live preview against the current context, missing artifacts dimmed; invalid profile reason | `ArtifactsSettingsPage.test.tsx` ("previews…", "shows why a profile cannot be previewed") |
| Off / on; save refused with the backend's reason | `ArtifactsSettingsPage.test.tsx`, `workflowSetupStore.test.ts` |
| Export to repo only after confirming | `ArtifactsSettingsPage.test.tsx` ("exports to the repository only after confirming") |
| Repo file wins: read-only, problem shown, "Edit file" opens it in the editor | `ArtifactsSettingsPage.test.tsx` ("shows a repository file read-only…", "says why an invalid repository file…") |
| "Detected: <preset> · Change" note in Artifacts | `ArtifactsPanel.test.tsx` ("shows a small Detected note…") |
| Feature picker in the Artifacts header (only with `{feature}`), picked feature resolves and watches | `ArtifactsPanel.test.tsx`, `artifactsStore.test.ts` |
| `artifacts-changed` with no paths refetches and watches again | `artifactsStore.test.ts` ("on a change of the project's setting…") |
| en/es | `ArtifactsSettingsPage.test.tsx` ("speaks Spanish"), `shared/i18n/i18n.test.ts` |
