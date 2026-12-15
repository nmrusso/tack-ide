/** Test entry of the catalog feature (R6, R9): fakes, fixtures, and what other tests drive. */
export { catalogBackend, installFakeCatalog, mockCatalogApi } from "./adapters/catalogApi.fake";
export { CatalogItemDetail } from "./ui/components/CatalogItemDetail";
export { useCatalogStore } from "./ui/stores/catalogStore";
