# Tack IDE on macOS

## Context
Tack IDE is Linux-only: it uses Linux APIs (waitid, SO_PEERCRED, O_PATH, /proc) that do not compile on
macOS, and it is packaged only as .deb and AppImage. macOS is Unix, so the hook socket, the login shell
and process groups carry over; what is missing is the Linux-specific parts and the packaging.

## Behavior
Same app, same features. Data under ~/Library/Application Support (already the case through
`dirs::data_dir()`). Sessions find the user's programs even when the app is opened from Finder, whose
PATH is bare. Cmd is the modifier for the app's shortcuts. Released as a universal .dmg from the same
tag as Linux, with in-app updates.

## Acceptance Criteria
Same lines as PLAN.md (S1–S9).

## Key Decisions
- macOS before Windows: closer to Linux, and the work in T1–T2 (portable wait, process module) is reused
  by the Windows plan.
- No Mac at hand: the gate runs on GitHub's macOS runners; the app itself is tried by the user (or a
  tester) on a Mac before the first macOS release is published.
- Unsigned for now (decided): signing and notarization need an Apple Developer account (99 USD a
  year). The release workflow signs and notarizes when its secrets exist; until then users allow the
  app in System Settings the first time, and in-app updates still work.
- The gate runs on GitHub's runners (`.github/workflows/ci.yml`, ubuntu and macOS) on the
  `desktop-ports` branch of the public repository; a tester with a Mac tries the app before release.
