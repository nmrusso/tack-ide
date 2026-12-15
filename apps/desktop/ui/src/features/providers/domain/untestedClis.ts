import type { ProviderKindView, ProviderView } from "@/bindings";

/** A detected CLI whose version is outside the range the app was tested with. */
export interface UntestedCli {
  provider: ProviderKindView;
  version: string;
  testedRange: string;
}

/** The key a dismissal is kept under: `provider + version` (a newer untested version warns again). */
export function cliNoticeKey(cli: Pick<UntestedCli, "provider" | "version">): string {
  return `${cli.provider}\n${cli.version}`;
}

/** The providers whose detected CLI version is untested (not installed or unknown ones are not). */
function untestedClis(providers: readonly ProviderView[] | null): UntestedCli[] {
  return (providers ?? []).flatMap((p) =>
    p.cliCompatibility.state === "untested"
      ? [{ provider: p.kind, version: p.cliCompatibility.version, testedRange: p.cliCompatibility.testedRange }]
      : [],
  );
}

/** The untested CLIs the user has not dismissed: what the status bar warns about. */
export function undismissedClis(providers: readonly ProviderView[] | null, dismissed: readonly string[]): UntestedCli[] {
  return untestedClis(providers).filter((cli) => !dismissed.includes(cliNoticeKey(cli)));
}
