import { create } from "zustand";
import { useChangesStore } from "@/features/changes";
import * as api from "@/features/reviews/adapters/reviewsApi";
import { isScopeOf, NO_COMMENTS, scopeKey } from "@/features/reviews/domain/reviewComments";
import type {
  Composer,
  JumpRequest,
  LinePick,
  PreviewResult,
  ReviewComment,
  ReviewErrorReason,
  ReviewLoadState,
  ReviewRequest,
  ReviewScope,
  ReviewSendRequest,
  SendResult,
} from "@/features/reviews/domain/types";
import { toUiError } from "@/shared/adapters/commandError";
import { filterRecord, upsertById } from "@/shared/lib/records";
import { createKeyedLoader } from "@/shared/lib/resource";
import { onSessionClosed } from "@/shared/lib/sessionClosed";

interface ReviewsState {
  /** Comments by scope (`scopeKey`), oldest first: drafts, outdated and sent. */
  comments: Readonly<Record<string, readonly ReviewComment[]>>;
  loadStates: Readonly<Record<string, ReviewLoadState>>;
  composer: Composer | null;
  /** The saved comments whose text is being edited now (ids). */
  editing: readonly string[];
  jump: JumpRequest | null;
  load: (scope: ReviewScope) => Promise<void>;
  /** Lists a scope's comments unless they were listed, or are being listed, already. */
  ensureLoaded: (scope: ReviewScope) => void;
  openComposer: (scope: ReviewScope, pick: LinePick) => void;
  closeComposer: () => void;
  setEditing: (commentId: string, editing: boolean) => void;
  /** Saves the composer's comment; resolves to why it was refused, or `null`. */
  add: (input: { subagentId: string | null; body: string }) => Promise<ReviewErrorReason | null>;
  update: (commentId: string, body: string) => Promise<ReviewErrorReason | null>;
  remove: (commentId: string) => Promise<ReviewErrorReason | null>;
  /** The message `send` would send now (nothing is kept). */
  preview: (request: ReviewRequest) => Promise<PreviewResult>;
  send: (request: ReviewSendRequest) => Promise<SendResult>;
  /** Brings a comment's line into view; one of the old side shows the diff side by side first. */
  requestJump: (target: Omit<JumpRequest, "seq">) => void;
  /** `review-comments-changed`: list that scope again if it is shown. */
  handleChanged: (scope: ReviewScope) => void;
  /** A session closed: its comments on every worktree, and a comment being written for it, go. */
  forget: (sessionId: string) => void;
}

function toReason(what: string, error: unknown): ReviewErrorReason {
  return toUiError(api.isReviewCommandError, error, `reviews: ${what}`).kind;
}

export const useReviewsStore = create<ReviewsState>()((set, get) => {
  /** Applies `change` to whichever scope holds the comment. */
  const mapScopes = (change: (list: readonly ReviewComment[]) => readonly ReviewComment[]) => {
    set((state) => ({
      comments: Object.fromEntries(Object.entries(state.comments).map(([key, list]) => [key, change(list)])),
    }));
  };

  const loader = createKeyedLoader<ReviewScope, ReviewComment[]>({
    key: scopeKey,
    fetch: (scope) => api.listReviewComments(scope),
    stateOf: (key) => get().loadStates[key],
    onStart: (key) => {
      set((state) => ({ loadStates: { ...state.loadStates, [key]: "loading" } }));
    },
    onLoad: (key, listed) => {
      set((state) => ({
        comments: { ...state.comments, [key]: listed },
        loadStates: { ...state.loadStates, [key]: "loaded" },
      }));
    },
    onFail: (key, error) => {
      toReason("list the review comments", error);
      set((state) => ({ loadStates: { ...state.loadStates, [key]: "failed" } }));
    },
  });

  return {
    comments: {},
    loadStates: {},
    composer: null,
    editing: [],
    jump: null,
    load: loader.load,
    ensureLoaded: (scope) => {
      void loader.ensure(scope);
    },
    openComposer: (scope, pick) => {
      set({ composer: { ...pick, scope } });
    },
    closeComposer: () => {
      set({ composer: null });
    },
    setEditing: (commentId, editing) => {
      set((state) => {
        const others = state.editing.filter((id) => id !== commentId);
        return { editing: editing ? [...others, commentId] : others };
      });
    },
    add: async ({ subagentId, body }) => {
      const composer = get().composer;
      if (!composer) return "invalidInput";
      const { scope, ...pick } = composer;
      try {
        const saved = await api.addReviewComment({ ...scope, ...pick, subagentId, body });
        const key = scopeKey(scope);
        set((state) => ({
          comments: { ...state.comments, [key]: upsertById(state.comments[key] ?? NO_COMMENTS, saved) },
          composer: state.composer === composer ? null : state.composer,
        }));
        return null;
      } catch (error) {
        return toReason("add the review comment", error);
      }
    },
    update: async (commentId, body) => {
      try {
        const saved = await api.updateReviewComment(commentId, body);
        mapScopes((list) => (list.some((c) => c.id === commentId) ? upsertById(list, saved) : list));
        return null;
      } catch (error) {
        return toReason("update the review comment", error);
      }
    },
    remove: async (commentId) => {
      try {
        await api.deleteReviewComment(commentId);
        mapScopes((list) => (list.some((c) => c.id === commentId) ? list.filter((c) => c.id !== commentId) : list));
        return null;
      } catch (error) {
        return toReason("delete the review comment", error);
      }
    },
    preview: async (request) => {
      try {
        return { ok: true, preview: await api.previewReview(request) };
      } catch (error) {
        return { ok: false, reason: toReason("preview the review", error) };
      }
    },
    send: async (request) => {
      try {
        const sent = await api.sendReview(request);
        const key = scopeKey(request);
        set((state) => ({
          comments: {
            ...state.comments,
            [key]: sent.comments.reduce<readonly ReviewComment[]>(upsertById, state.comments[key] ?? NO_COMMENTS),
          },
        }));
        return { ok: true, sent };
      } catch (error) {
        const reason = toReason("send the review", error);
        return { ok: false, reason, detail: api.isReviewCommandError(error) ? error.message : null };
      }
    },
    requestJump: (target) => {
      // A line of the old side is only a line side by side: the jump switches the layout first.
      const changes = useChangesStore.getState();
      if (target.side === "old" && changes.diffMode === "unified") changes.setDiffMode("split");
      set((state) => ({ jump: { ...target, seq: (state.jump?.seq ?? 0) + 1 } }));
    },
    handleChanged: (scope) => {
      void loader.refresh(scope);
    },
    forget: (sessionId) => {
      const gone = Object.keys(get().loadStates).filter((key) => isScopeOf(key, sessionId));
      for (const key of gone) loader.forget(key);
      const kept = (_: unknown, key: string) => !isScopeOf(key, sessionId);
      set((state) => ({
        comments: filterRecord(state.comments, kept),
        loadStates: filterRecord(state.loadStates, kept),
        composer: state.composer?.scope.sessionId === sessionId ? null : state.composer,
      }));
    },
  };
});

/** Whether a review comment on the session's work is being written or edited: closing it loses that text. */
export function isWritingComment(sessionId: string): boolean {
  const { composer, editing, comments } = useReviewsStore.getState();
  if (composer?.scope.sessionId === sessionId) return true;
  return Object.entries(comments).some(
    ([key, listed]) => isScopeOf(key, sessionId) && listed.some((comment) => editing.includes(comment.id)),
  );
}

onSessionClosed((sessionId) => {
  useReviewsStore.getState().forget(sessionId);
});
