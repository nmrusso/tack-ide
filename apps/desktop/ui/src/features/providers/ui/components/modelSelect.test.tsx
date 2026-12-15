import { act, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { StrictMode, useId, useState } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import type { ProviderKindView, ProviderModelView } from "@/bindings";
import * as providersApi from "@/features/providers/adapters/providersApi";
import { resetProvidersApiFake } from "@/features/providers/adapters/providersApi.fake";
import { i18n } from "@/shared/i18n";
import { installFakeResizeObserver } from "@/shared/testing/fakeResizeObserver";
import { settle } from "@/shared/testing/settle";
import { ModelSelect } from "./ModelSelect";

/** The list a model is chosen from (S8), on its own: what it offers, what it reports, where the keyboard goes. */

vi.mock("@/features/providers/adapters/providersApi", async (importOriginal) =>
  (await import("@/features/providers/adapters/providersApi.fake")).mockProvidersApi(importOriginal),
);

const CODEX_MODELS: ProviderModelView[] = [
  { id: "model-b", name: "Model B" },
  { id: "model-a", name: "Model A" },
];

const onChange = vi.fn<(model: string | null) => void>();

function Harness({ provider, initial }: { provider: ProviderKindView; initial: string | null }) {
  const id = useId();
  const [value, setValue] = useState(initial);
  const change = (model: string | null) => {
    onChange(model);
    setValue(model);
  };
  return (
    <>
      <label htmlFor={id}>Model</label>
      <ModelSelect
        id={id}
        provider={provider}
        value={value}
        onChange={change}
        renderOther={({ label, placeholder, close }) => (
          <input
            aria-label={label}
            placeholder={placeholder}
            value={value ?? ""}
            onChange={(event) => {
              change(event.target.value === "" ? null : event.target.value);
            }}
            onKeyDown={(event) => {
              if (event.key !== "Enter") return;
              event.preventDefault();
              close();
            }}
          />
        )}
      />
    </>
  );
}

async function renderSelect(initial: string | null = null, provider: ProviderKindView = "codex") {
  const user = userEvent.setup();
  render(
    <StrictMode>
      <Harness provider={provider} initial={initial} />
    </StrictMode>,
  );
  await settle();
  return user;
}

const list = () => screen.getByRole("combobox", { name: "Model" });
const options = () => screen.getAllByRole("option").map((option) => option.textContent);

beforeEach(() => {
  resetProvidersApiFake();
  onChange.mockReset();
  installFakeResizeObserver();
  vi.mocked(providersApi.listProviderModels).mockResolvedValue(CODEX_MODELS);
});

describe("ModelSelect", () => {
  it("offers Default, the provider's models in their order and Other…, and reports the model's id", async () => {
    const user = await renderSelect();
    expect(providersApi.listProviderModels).toHaveBeenCalledWith("codex");
    expect(list()).toHaveTextContent("Default");

    await user.click(list());
    expect(options()).toEqual(["Default", "Model B", "Model A", "Other…"]);
    await user.click(screen.getByRole("option", { name: "Model A" }));
    expect(onChange).toHaveBeenLastCalledWith("model-a");
    expect(list()).toHaveTextContent("Model A");

    await user.click(list());
    await user.click(screen.getByRole("option", { name: "Default" }));
    expect(onChange).toHaveBeenLastCalledWith(null);
  });

  it("shows the current model as chosen even when it is not in the list", async () => {
    const user = await renderSelect("my-model");
    expect(list()).toHaveTextContent("my-model");

    await user.click(list());
    expect(options()).toEqual(["Default", "Model B", "Model A", "my-model", "Other…"]);
    expect(screen.getByRole("option", { name: "my-model", selected: true })).toBeInTheDocument();
  });

  it("a model named like the list's own entries is still a model", async () => {
    await renderSelect("default");
    expect(list()).toHaveTextContent("default");
    expect(list()).not.toHaveTextContent("Default");
  });

  it("Other… opens a field that takes the keyboard, its text selected; closing it gives it back to the list", async () => {
    const user = await renderSelect("model-a");

    list().focus();
    // The list moves its focus a task after each key.
    for (const key of ["{Enter}", "{End}", "{Enter}"]) {
      await user.keyboard(key);
      await settle();
    }

    const other = screen.getByRole("textbox", { name: "Other Codex model" });
    expect(other).toHaveFocus();
    expect(list()).toHaveTextContent("Other…");
    await user.keyboard("typed-model");
    expect(onChange).toHaveBeenLastCalledWith("typed-model");

    await user.keyboard("{Enter}");
    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
    expect(list()).toHaveFocus();
    expect(list()).toHaveTextContent("typed-model");
  });

  it("choosing a model from the list closes the field", async () => {
    const user = await renderSelect();
    await user.click(list());
    await user.click(screen.getByRole("option", { name: "Other…" }));
    expect(screen.getByRole("textbox")).toBeInTheDocument();

    await user.click(list());
    await user.click(screen.getByRole("option", { name: "Model B" }));

    expect(screen.queryByRole("textbox")).not.toBeInTheDocument();
    expect(onChange).toHaveBeenLastCalledWith("model-b");
  });

  it("still offers Default, the current model and Other… while the list loads or when it cannot be read", async () => {
    vi.spyOn(console, "warn").mockImplementation(() => undefined);
    vi.mocked(providersApi.listProviderModels).mockRejectedValue(new Error("ipc"));
    const user = await renderSelect("opus", "claude");

    await user.click(list());
    expect(options()).toEqual(["Default", "opus", "Other…"]);
  });

  it("speaks Spanish", async () => {
    const user = await renderSelect();
    await act(() => i18n.changeLanguage("es"));

    await user.click(list());
    expect(options()).toEqual(["Predeterminado", "Model B", "Model A", "Otro…"]);
    await user.click(screen.getByRole("option", { name: "Otro…" }));
    expect(screen.getByRole("textbox", { name: "Otro modelo de Codex" })).toHaveAttribute("placeholder", "Nombre del modelo");
  });
});
