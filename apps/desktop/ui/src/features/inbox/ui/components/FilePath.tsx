import { VisibleText } from "@/shared/ui/atoms/visible-text";

/** The file a request is about, whole: it wraps, it is never cut. */
export function FilePath({ path }: { path: string }) {
  return (
    <code className="block min-w-0 font-mono text-xs break-all text-muted-foreground">
      <VisibleText>{path}</VisibleText>
    </code>
  );
}
