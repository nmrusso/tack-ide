/** Test entry of the agents feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { emitAgentsChanged, mockAgentsApi, resetAgentsApiFake } from "./adapters/agentsApi.fake";
export { agentRun, transcriptPage } from "./domain/agentRuns.fixtures";
export { SubagentView } from "./ui/components/SubagentView";
