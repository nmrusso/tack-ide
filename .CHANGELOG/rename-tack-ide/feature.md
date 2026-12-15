# Rename to Tack IDE

## Context
The product was developed as "AI Sessions IDE" (`ai-sessions-ide`, hook program `aiside-hook`, env prefix
`AISIDE_`). Before the first public release it is renamed to **Tack IDE**: the old name was descriptive but
generic, and many names in this niche are taken. "Tack" is the gear used to drive a horse (and "change tack"
means changing course); "Tack IDE" was checked against same-niche products and package registries.

## Behavior
- Every user-visible name, binary, package, path, env var and release file uses the new name (see the table in
  PLAN.md).
- On first start, the new build moves the old data folder and the old webview folders to their new places, and
  copies old UI preferences to the new storage prefix, so nothing the user had is lost.
- The move is all-or-nothing and never merges: if the new folder already exists, the old one is left alone; if
  the old app is still running, nothing moves and the user is asked to close it.

## Acceptance Criteria
Same lines as PLAN.md § Acceptance.

## Key Decisions
- **Move, not copy**: one folder rename on the same filesystem is atomic and cheap; a copy would double disk
  use and leave two diverging states. If the old build is run again after the upgrade it starts empty — the
  upgrade is one-way.
- **Bundle identifier `io.github.nmrusso.tack-ide`**: replaces `dev.aisessionsides.desktop` (a typo, PLAN R7-43 of the
  integrity cleanup). No custom domain: the site lives on GitHub Pages and releases on GitHub Releases, so the
  reverse-DNS id follows the GitHub owner (the form Flathub expects for GitHub-hosted apps).
- **Env prefix `TACK_`**: short and readable in session environments.
- **Old names live only in the migration code** (and its tests and docs), so the rest of the repo can be
  checked with one grep.
- **History untouched**: `.CHANGELOG/` plans keep the old name; they describe the past.
