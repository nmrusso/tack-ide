import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { csvPreview } from "../../domain/csv";

export function CsvTable({ source }: { source: string }) {
  const { t } = useTranslation();
  const { rows, truncated } = useMemo(() => csvPreview(source), [source]);
  return (
    <>
      {truncated && <p className="text-xs text-muted-foreground">{t("files.editor.csvLimit")}</p>}
      <table className="w-full border-collapse text-left text-xs">
        <tbody>
          {rows.map((row, i) => (
            <tr key={i} className="even:bg-muted/40 hover:bg-accent">
              <th className="sticky left-0 bg-card px-2 text-muted-foreground" scope="row">{i + 1}</th>
              {row.map((value, j) => (
                <td key={j} className="max-w-96 min-w-20 border p-2 whitespace-pre-wrap break-words">{value}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </>
  );
}
