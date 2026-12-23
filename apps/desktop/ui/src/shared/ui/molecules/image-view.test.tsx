import { fireEvent, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { renderApp } from "@/shared/testing/renderApp";
import { pictureOf, pngOf } from "@/shared/testing/pictures";
import { ImageView } from "./image-view";

const LABELS = { fit: "Fit", actual: "Real size", failed: "Cannot be shown", tooLarge: ({ width, height, limit }: { width: number; height: number; limit: number }) => `${String(width)} by ${String(height)}, over ${String(limit)}` };

it("fits the picture until a click or its button shows it at its own size", async () => {
  const { user } = await renderApp(() => <ImageView src={pngOf()} alt="A chart" labels={LABELS} />);
  const image = screen.getByRole("img", { name: "A chart" });
  expect(image).toHaveAttribute("data-size", "fit");
  await user.click(image);
  expect(image).toHaveAttribute("data-size", "actual");
  await user.click(screen.getByRole("button", { name: "Fit" }));
  expect(image).toHaveAttribute("data-size", "fit");
});

it("says so when the picture cannot be drawn", async () => {
  await renderApp(() => <ImageView src={pngOf()} alt="A chart" labels={LABELS} />);
  fireEvent.error(screen.getByRole("img"));
  expect(screen.getByRole("alert")).toHaveTextContent("Cannot be shown");
});

it("draws no picture that is too large, nor one that does not say how large it is", async () => {
  await renderApp(() => (
    <>
      <ImageView src={pngOf(30_000, 30_000)} alt="Huge" labels={LABELS} action={<button type="button">Elsewhere</button>} />
      <ImageView src={pictureOf("png", [1])} alt="Broken" labels={LABELS} />
    </>
  ));
  expect(screen.getByText("30000 by 30000, over 50")).toBeInTheDocument();
  expect(screen.getByRole("alert")).toHaveTextContent("Cannot be shown");
  expect(screen.queryByRole("img")).not.toBeInTheDocument();
  expect(screen.getAllByRole("button").map((button) => button.textContent)).toEqual(["Elsewhere"]);
});
