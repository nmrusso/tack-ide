/** Test entry of the documents feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { emitDocumentsChanged, resetDocumentsApiFake } from "./adapters/documentsApi.fake";
export { sessionDocument } from "./domain/documents.fixtures";
export { useDocumentsEvents } from "./ui/hooks/useDocuments";
export { useDocumentsStore } from "./ui/stores/documentsStore";
