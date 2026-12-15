import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { Question } from "@/features/inbox/domain/types";
import type { QuestionDraft as Draft, RequestKey } from "@/features/inbox/domain/requests";
import { useInboxStore } from "@/features/inbox/ui/stores/inboxStore";
import { Button } from "@/shared/ui/atoms/button";
import { Input } from "@/shared/ui/atoms/input";

const EMPTY: Draft = { picked: [], own: "" };

/** A question's answer as Claude takes it: the picks joined by `", "` (and the user's words), or `""`. */
function answerOf(question: Question, draft: Draft): string {
  const own = draft.own.trim();
  if (!question.multiSelect) return own !== "" ? own : (draft.picked[0] ?? "");
  return [...draft.picked, ...(own === "" ? [] : [own])].join(", ");
}

interface QuestionFormProps {
  /** The request: what is picked and typed is kept with it until it is answered. */
  requestKey: RequestKey;
  questions: readonly Question[];
  disabled: boolean;
  onSubmit: (answers: Record<string, string>) => void;
}

/**
 * An `AskUserQuestion` request as a form: per question its options (radios, or checkboxes when
 * several may be picked) and a field for the user's own words. Sends once every question has an
 * answer. What is picked and typed survives closing the inbox.
 */
export function QuestionForm({ requestKey, questions, disabled, onSubmit }: QuestionFormProps) {
  const { t } = useTranslation();
  const formId = useId();
  const drafts = useInboxStore((s) => s.questionDrafts[requestKey]);
  const draftAt = (index: number) => drafts?.[index] ?? EMPTY;
  const update = (index: number, change: (draft: Draft) => Draft) => {
    useInboxStore.getState().setQuestionDraft(requestKey, index, change(draftAt(index)));
  };
  const answers = questions.map((question, index) => answerOf(question, draftAt(index)));
  const complete = answers.every((answer) => answer !== "");

  return (
    <form
      className="flex flex-col gap-3"
      onSubmit={(event) => {
        event.preventDefault();
        if (!complete || disabled) return;
        onSubmit(Object.fromEntries(questions.map((question, index) => [question.question, answers[index] ?? ""])));
      }}
    >
      {questions.map((question, index) => {
        const draft = draftAt(index);
        const name = `${formId}-${index}`;
        return (
          <fieldset key={question.question} aria-label={question.question} className="flex flex-col gap-1.5">
            <div className="flex items-baseline gap-2 text-sm">
              {question.header && (
                <span className="shrink-0 rounded bg-muted px-1 text-[0.65rem] font-medium text-muted-foreground uppercase">
                  {question.header}
                </span>
              )}
              <span className="font-medium">{question.question}</span>
              {question.multiSelect && <span className="text-xs text-muted-foreground">{t("inbox.question.pickAny")}</span>}
            </div>
            {question.options.map((option, optionIndex) => {
              const descriptionId = `${name}-${optionIndex}-description`;
              const checked = draft.picked.includes(option.label);
              return (
                <label key={option.label} className="flex items-start gap-2 text-xs">
                  <input
                    type={question.multiSelect ? "checkbox" : "radio"}
                    name={name}
                    checked={checked}
                    aria-describedby={option.description ? descriptionId : undefined}
                    onChange={() => {
                      update(index, (current) =>
                        question.multiSelect
                          ? {
                              ...current,
                              picked: checked
                                ? current.picked.filter((label) => label !== option.label)
                                : [...current.picked, option.label],
                            }
                          : { picked: [option.label], own: "" },
                      );
                    }}
                    className="mt-0.5"
                  />
                  <span className="flex flex-col">
                    <span>{option.label}</span>
                    {option.description && (
                      <span id={descriptionId} className="text-muted-foreground">
                        {option.description}
                      </span>
                    )}
                  </span>
                </label>
              );
            })}
            <Input
              aria-label={t("inbox.question.otherLabel")}
              placeholder={t("inbox.question.otherPlaceholder")}
              value={draft.own}
              onChange={(event) => {
                const own = event.target.value;
                update(index, (current) => (question.multiSelect ? { ...current, own } : { picked: [], own }));
              }}
              className="h-7 text-xs md:text-xs"
            />
          </fieldset>
        );
      })}
      <div>
        <Button type="submit" size="xs" disabled={!complete || disabled}>
          {t("inbox.question.send")}
        </Button>
      </div>
    </form>
  );
}
