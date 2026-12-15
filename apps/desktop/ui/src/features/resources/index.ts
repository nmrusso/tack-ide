/**
 * Public API of the resources module, for other modules.
 *
 * - `ResourceButton`: the app's CPU and memory, opening each session's.
 * - `useResources()`: the app root's wiring of Resources (mount once).
 */
export { ResourceButton } from "./ui/components/ResourceButton";
export { useResources } from "./ui/hooks/useResources";
