# m15-session-sets — tests

| Scenario | Test file |
|---|---|
| T2 Save sessions as… (project menu) parks every open session under a name, with the panes' layout | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Keep them open saves without closing; the set becomes the project's active one | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Empty / too long set name refused in the dialog, no backend call | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Save current set (restored set active) defaults to Update; Save as new names a new set | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Sidebar "Saved sets": folded group, name, session count, saved date; newest first | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Rename a set; delete only after confirm | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 `session-sets-changed` lists the project's sets again | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Spanish copy (sidebar group, restore button) | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Round trip: save → restore resumes each entry in a new session, panes as saved, saved focus types (StrictMode) | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 `fresh` / `cwdMissing` / `failed` / resume refused → fresh start where possible, one summary toast + terminal notices | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Resumed CLI ending with an error within the grace period starts fresh with a notice; later endings are left alone | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Restore with open sessions asks first: close them / keep them alongside / save them as a new set first | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Restore and forget (set menu) deletes the set | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Palette lists Save sessions as… and Restore per set; Restore asks first when sessions are open | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Layout remap: panes renamed to the new sessions; missing entries keep the old id; non-layout text ignored | `apps/desktop/ui/src/sessions/sets/components/setLayout.test.ts` |
| T2 Store: latest listing wins, failures keep the list, put/drop, active set = newest holding an open session | `apps/desktop/ui/src/sessions/sets/store/sessionSetsStore.test.ts` |
| T2 Keep them open alongside: open sessions keep their panes; the set's arrangement (or its first session's pane) goes beside them, its focus typing | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 Close them / save first: the set's arrangement replaces the project's | `apps/desktop/ui/src/sessions/sets/components/sessionSets.test.tsx` |
| T2 placeBeside: current panes kept, added arrangement to the right (stacked one nested as a column), fresh pane ids, duplicate/empty panels emptied; singlePaneLayout | `apps/desktop/ui/src/sessions/sets/components/setLayout.test.ts` |
