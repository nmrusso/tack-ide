import { describe, expect, it } from "vitest";
import { sessionDocument } from "./documents.fixtures";
import { documentAt, folderLabel, imagePosition } from "./documentList";

describe("imagePosition", () => {
  const list = [
    sessionDocument("/tmp/c.png"),
    sessionDocument("/tmp/notes.md"),
    sessionDocument("/tmp/gone.png", { missing: true }),
    sessionDocument("/app/b.png"),
    sessionDocument("/tmp/a.png"),
  ];

  it("counts the images of the list only, skipping the ones that are gone, and stops at the ends", () => {
    expect(imagePosition(list, "/tmp/c.png")).toMatchObject({ position: 1, count: 3, previous: null, next: { path: "/app/b.png" } });
    expect(imagePosition(list, "/app/b.png")).toMatchObject({ position: 2, previous: { path: "/tmp/c.png" }, next: { path: "/tmp/a.png" } });
    expect(imagePosition(list, "/tmp/a.png")).toMatchObject({ position: 3, next: null });
  });

  it("keeps the place of the one shown when it goes, and has none for what is not listed", () => {
    expect(imagePosition(list, "/tmp/gone.png")).toMatchObject({ position: 2, count: 4 });
    expect(imagePosition(list, "/tmp/other.png")).toBeNull();
    expect(imagePosition(list, "/tmp/notes.md")).toBeNull();
  });
});

describe("folderLabel", () => {
  it.each([
    ["/home/dev/app", "app"],
    ["/home/dev/app/docs/img", "docs/img"],
    ["/home/dev/reports", "~/reports"],
    ["/home/dev", "~"],
    ["/tmp/shots", "/tmp/shots"],
    ["/home/developer/x", "/home/developer/x"],
  ])("shows %s as %s", (folder, label) => {
    expect(folderLabel(folder, "/home/dev/app", "/home/dev")).toBe(label);
  });

  it("shows a folder whole while the home folder is not known", () => {
    expect(folderLabel("/home/dev/reports", "/work/app", null)).toBe("/home/dev/reports");
  });
});

it("finds a listed document by its path", () => {
  const document = sessionDocument("/tmp/a.png");
  expect(documentAt([document], "/tmp/a.png")).toBe(document);
  expect(documentAt([document], "/tmp/b.png")).toBeUndefined();
});
