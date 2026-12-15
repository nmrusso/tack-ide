import { screen } from "@testing-library/react";
import { Layers } from "lucide-react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { LabeledSelect } from "./labeled-select";

function Picker({ initial, onPick }: { initial: string | null; onPick: (value: string | null) => void }) {
  const [value, setValue] = useState(initial);
  return (
    <LabeledSelect
      icon={Layers}
      label="Feature"
      title="specs/"
      value={value}
      unsetLabel="Auto (002-albums)"
      options={["002-albums", "001-photos"]}
      onValueChange={(next) => {
        onPick(next);
        setValue(next);
      }}
    />
  );
}

describe("LabeledSelect", () => {
  it("is a named select showing the unset option while nothing is picked", async () => {
    await renderApp(() => <Picker initial={null} onPick={vi.fn()} />);

    const select = screen.getByRole("combobox", { name: "Feature" });
    expect(select).toHaveTextContent("Auto (002-albums)");
    expect(select).toHaveAttribute("title", "specs/");
  });

  it("reports the option picked, and null for the unset option", async () => {
    const onPick = vi.fn<(value: string | null) => void>();
    const { user } = await renderApp(() => <Picker initial={null} onPick={onPick} />);

    await user.click(screen.getByRole("combobox", { name: "Feature" }));
    await user.click(await screen.findByRole("option", { name: "001-photos" }));
    expect(onPick).toHaveBeenLastCalledWith("001-photos");
    expect(screen.getByRole("combobox", { name: "Feature" })).toHaveTextContent("001-photos");

    await user.click(screen.getByRole("combobox", { name: "Feature" }));
    await user.click(await screen.findByRole("option", { name: "Auto (002-albums)" }));
    expect(onPick).toHaveBeenLastCalledWith(null);
  });

  it("lists a picked value that is no longer an option, so it still shows", async () => {
    const { user } = await renderApp(() => <Picker initial="000-gone" onPick={vi.fn()} />);

    const select = screen.getByRole("combobox", { name: "Feature" });
    expect(select).toHaveTextContent("000-gone");
    await user.click(select);
    expect(await screen.findAllByRole("option")).toHaveLength(4);
  });
});
