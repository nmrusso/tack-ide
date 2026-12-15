/**
 * Public API of the storage feature, for the composition root (TECHNICAL.md §6.1).
 *
 * - `useStorageStatus()`: asks once how this run's database startup went (`loaded`, `blocking`).
 * - `useStorageStore` and `isStorageReady(state)`: the storage status, and whether it accepts changes.
 * - `StorageFailedScreen`: the blocking screen of a failed startup; `StorageReadOnlyBanner`: the strip
 *   shown while nothing is saved.
 */
export { useStorageStatus } from "./ui/hooks/useStorageStatus";
export { isStorageReady } from "./domain/storageState";
export { useStorageStore } from "./ui/stores/storageStore";
export { StorageFailedScreen } from "./ui/components/StorageFailedScreen";
export { StorageReadOnlyBanner } from "./ui/components/StorageReadOnlyBanner";
