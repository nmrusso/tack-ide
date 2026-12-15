import type { en } from "./resources";

// The English resource types every `t()` key: an unknown key fails to compile.
declare module "i18next" {
  interface CustomTypeOptions {
    defaultNS: "translation";
    resources: { translation: typeof en };
  }
}
