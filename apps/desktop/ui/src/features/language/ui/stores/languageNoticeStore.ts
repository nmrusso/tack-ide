import { create } from "zustand";
import { omitKey } from "@/shared/lib/records";
import type { LanguageNotices, LanguageServerNotice } from "../../domain/types";

interface LanguageNoticeState {
  /** By `root` + language id. */
  notices: Readonly<Record<string, LanguageServerNotice>>;
  /** Missing servers the user dismissed, by the same keys: reported again, they stay hidden for the rest of the run. */
  dismissed: readonly string[];
  /**
   * Projects (ids; for a folder in none, its path) whose untrusted-folder notice the user dismissed,
   * with the projects' `trustRevision` then: it stays hidden until the trust is taken back after that.
   */
  dismissedTrust: Readonly<Record<string, number>>;
  report: (root: string, notice: LanguageServerNotice) => void;
  /** The language's server is ready in `root` (installed meanwhile): its notice goes away. */
  clear: (root: string, languageId: string) => void;
  dismiss: (root: string, languageId: string) => void;
  dismissTrust: (project: string, trustRevision: number) => void;
  noticeFor: (root: string, languageId: string) => LanguageServerNotice | null;
}

const keyOf = (root: string, languageId: string) => `${root}\n${languageId}`;

const INITIAL = { notices: {}, dismissed: [], dismissedTrust: {} } satisfies Partial<LanguageNoticeState>;

export const useLanguageNoticeStore = create<LanguageNoticeState>()((set, get) => ({
  ...INITIAL,
  report: (root, notice) => {
    const key = keyOf(root, notice.languageId);
    if (notice.status !== "untrusted" && get().dismissed.includes(key)) {
      get().clear(root, notice.languageId);
      return;
    }
    set((state) => ({ notices: { ...state.notices, [key]: notice } }));
  },
  clear: (root, languageId) => {
    const key = keyOf(root, languageId);
    if (!(key in get().notices)) return;
    set((state) => ({
      notices: omitKey(state.notices, key),
    }));
  },
  dismiss: (root, languageId) => {
    get().clear(root, languageId);
    set((state) => ({ dismissed: [...state.dismissed, keyOf(root, languageId)] }));
  },
  dismissTrust: (project, trustRevision) => {
    set((state) => ({ dismissedTrust: { ...state.dismissedTrust, [project]: trustRevision } }));
  },
  noticeFor: (root, languageId) => get().notices[keyOf(root, languageId)] ?? null,
}));

/** The notices port of the LSP client, backed by this store (what `MissingLanguageServerNotice` and
 * `UntrustedFolderNotice` show). */
export const languageNotices: LanguageNotices = {
  report: (root, notice) => {
    useLanguageNoticeStore.getState().report(root, notice);
  },
  clear: (root, languageId) => {
    useLanguageNoticeStore.getState().clear(root, languageId);
  },
};
