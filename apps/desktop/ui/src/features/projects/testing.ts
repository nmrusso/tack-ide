/** Test entry of the projects feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { emitProjectTrustChanged, mockProjectsApi, resetProjectsApiFake, seedOpenProjects } from "./adapters/projectsApi.fake";
export { emitWorktreesChanged, mockWorktreesApi, resetWorktreesApiFake } from "./adapters/worktreesApi.fake";
export { alpha, beta, project } from "./domain/projects.fixtures";
export { workContext } from "./domain/workContext.fixtures";
export { useProjectsEvents } from "./ui/hooks/useProjectsEvents";
