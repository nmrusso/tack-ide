import type { TFunction } from "i18next";
import type { PendingRequest, PermissionSuggestion } from "./types";
import { toVisible } from "@/shared/lib/invisibleCharacters";
import { formatList } from "@/shared/lib/list";

/** The request's name in lists (what does not show, as codes): `Bash: pnpm test`, the tool alone, or what an `openSession` item is. */
export function requestLabel(t: TFunction, request: PendingRequest): string {
  if (request.toolName === null) return t(`inbox.item.kinds.${request.kind}`);
  return toVisible(request.summary === "" ? request.toolName : `${request.toolName}: ${request.summary}`);
}

/** What a request asks for, in a few words (`Bash: pnpm test`, `Question: Which database?`, `Plan`). */
function requestAsks(t: TFunction, request: PendingRequest): string {
  if (request.kind !== "question" && request.kind !== "plan") return requestLabel(t, request);
  const kind = t(`inbox.item.kinds.${request.kind}`);
  return toVisible(request.summary === "" ? kind : `${kind}: ${request.summary}`);
}

/** That an agent waits for the user and what for, saying so when only the terminal takes the answer. */
export function waitingText(t: TFunction, request: PendingRequest): string {
  const what = requestAsks(t, request);
  return request.kind === "openSession" ? t("inbox.waiting.inTerminal", { what }) : t("inbox.waiting.forYou", { what });
}

/** The subagent asking (`Explore · Map the order queries`), or `null` for the session's main agent. */
export function subagentLabel(t: TFunction, request: PendingRequest): string | null {
  if (request.agentId === null) return null;
  const type = request.agentType ?? t("inbox.item.subagent");
  return toVisible(
    request.agentDescription ? t("inbox.item.subagentLabel", { type, description: request.agentDescription }) : type,
  );
}

/** What "always allow" keeps: `Bash(pnpm test:*)`, a mode, directories, or the suggestion's kind. */
export function suggestionRule(t: TFunction, language: string, suggestion: PermissionSuggestion): string {
  if (suggestion.rules.length > 0) {
    const rules = suggestion.rules.map((rule) => (rule.ruleContent ? `${rule.toolName}(${rule.ruleContent})` : rule.toolName));
    return formatList(rules, language, "unit");
  }
  if (suggestion.kind === "setMode" && suggestion.mode) return t("inbox.suggestion.setMode", { mode: suggestion.mode });
  if (suggestion.directories.length > 0) {
    return t("inbox.suggestion.addDirectories", { directories: formatList(suggestion.directories, language) });
  }
  return suggestion.kind;
}

const DESTINATIONS = ["localSettings", "projectSettings", "userSettings", "session"] as const;
type KnownDestination = (typeof DESTINATIONS)[number];
const isKnown = (destination: string): destination is KnownDestination =>
  (DESTINATIONS as readonly string[]).includes(destination);

/** Where Claude keeps a suggestion, in words (`null` when it does not say). */
export function suggestionDestination(t: TFunction, suggestion: PermissionSuggestion): string | null {
  const { destination } = suggestion;
  if (destination === null) return null;
  return isKnown(destination) ? t(`inbox.destinations.${destination}`) : destination;
}
