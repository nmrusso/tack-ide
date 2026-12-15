import type {
  AssistCommandError,
  AssistFailureKindView,
  AssistModeView,
  AssistProgressEvent_Deserialize,
  AssistTargetView,
  ProviderKindView,
  StartAssistCommand_Deserialize,
} from "@/bindings";

export type AssistMode = AssistModeView;
export type AssistTarget = AssistTargetView;
export type AssistProvider = ProviderKindView;
export type StartAssist = StartAssistCommand_Deserialize;
/** One step of a running request (`text`, `tool`, then `done` or `error`). */
export type AssistProgress = AssistProgressEvent_Deserialize;
/** Why a running request ended without a result. */
export type AssistFailureKind = AssistFailureKindView;
/** Why `startAssist` itself refused. */
export type AssistCommandErrorKind = AssistCommandError["kind"];
