import { Bot, GitCompareArrows, GitPullRequest, Images, ListChecks, Sparkles } from "lucide-react";
import { DOCUMENTS_TAB } from "@/features/documents";
import type { RightPanelTab } from "@/features/layout";
import { ArtifactsTab, ChangesTab, DocumentsTab, DocumentsTabCount, PullRequestsTab, SkillsTab, SubagentsTab } from "./contextPanels";

/**
 * The right panel's tabs, in their default order (TECHNICAL.md §5, the dock tab catalogue): each
 * follows the work context the workbench computes, given as a prop. The composition root hands them
 * to the layout's `RightPanel`; modules bring theirs to the front by id
 * (`useRightPanelStore.show("subagents")`).
 */
export const RIGHT_PANEL_TABS: readonly RightPanelTab[] = [
  { id: "changes", labelKey: "layout.rightPanel.changes", icon: GitCompareArrows, content: <ChangesTab /> },
  { id: "pulls", labelKey: "layout.rightPanel.pulls", icon: GitPullRequest, content: <PullRequestsTab /> },
  { id: "subagents", labelKey: "layout.rightPanel.subagents", icon: Bot, content: <SubagentsTab /> },
  { id: "artifacts", labelKey: "layout.rightPanel.artifacts", icon: ListChecks, content: <ArtifactsTab /> },
  { id: DOCUMENTS_TAB, labelKey: "layout.rightPanel.documents", icon: Images, badge: <DocumentsTabCount />, content: <DocumentsTab /> },
  { id: "skills", labelKey: "layout.rightPanel.skills", icon: Sparkles, content: <SkillsTab /> },
];
