/**
 * Public API of the updates feature, for the composition root.
 *
 * - `useUpdatesEvents()`: follows the newer release the backend finds (mount once).
 * - `UpdateNotice`: the strip that offers it, its download and the restart.
 */
export { useUpdatesEvents } from "./ui/hooks/useUpdatesEvents";
export { UpdateNotice } from "./ui/components/UpdateNotice";
