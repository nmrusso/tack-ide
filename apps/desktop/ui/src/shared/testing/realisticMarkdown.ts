/** A project's README as people write them: what must look the same whatever the Markdown limits are. */
export const README = `# Parcel Tracker

[![CI](https://example.com/ci.svg)](https://example.com/ci) ![License](docs/license.png)

A small service that follows parcels and *tells you* when one **moves**. See the
[guide](docs/guide.md), the [API](https://example.com/api "API reference") or https://example.com/help.

## Install

1. Clone the repository
2. Run the installer:

   \`\`\`bash
   pnpm install
   pnpm dev --port 3000
   \`\`\`
3. Open \`http://localhost:3000\`

> **Note:** the first start creates the database.
>
> - It takes about a minute
>   - less on a fast disk

| Option      | Default | What it does                  |
| ----------- | :-----: | ----------------------------: |
| \`--port\`    | 3000    | Where it listens              |
| \`--verbose\` | _off_   | Logs ~~everything~~ requests  |

Setext heading
--------------

Line one with a hard break\\
line two, an escaped \\*star\\*, &copy; and a footnote[^1].

<details><summary>More</summary>hidden</details>

\`\`\`ts
export const limit = (a: number, b: number) => a * b;
\`\`\`

    indented code

---

[^1]: Footnotes work too.

[guide]: docs/guide.md
`;

/** A plan with its tasks as an agent keeps it. */
export const PLAN = `# Plan: faster search

Status: **in progress**. Branch \`faster-search\`.

## Tasks

- [x] **T1** Index the titles (\`search/index.ts\`)
  - [x] Tests for accents: "canción", "ñandú"
  - [x] Keep the old order when scores match
- [ ] **T2** Rank by date, see [A3](#acceptance)
  1. Read \`updated_at\`
  2. Decay it
- [ ] T3 Remove snake_case_names and 2 * 3 * 4 from the results

## Acceptance

* **A1** Given a query, when it has no match, then the list says so.
* **A2** Given 10,000 titles, then it answers in < 50 ms.

| Task | Owner | State |
|---|---|---|
| T1 | agent | done |
| T2 | agent | open |
`;

/** One-line texts (task labels) as plans have them. */
export const LABELS = [
  "T1 Build the backend",
  "**T17** Read `task lists` a few at a time and say *what was cut*",
  "See [the plan](https://example.com/plan) or https://example.com, ~~not~~ [local](docs/a.md)",
  "Keep snake_case_names, 2 * 3 * 4, a < b && c > d, <kbd>Ctrl</kbd> and ![shot](a.png)",
  "Escaped \\*star\\* &amp; a `code with | pipe`",
];
