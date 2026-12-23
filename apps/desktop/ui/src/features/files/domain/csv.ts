// Commas, semicolons or tabs: whichever the first row has most of. Bound both DOM dimensions even for a file made entirely of delimiters.
export function csvPreview(source: string) {
  const text = source.replace(/^\uFEFF/, "");
  let inQuotes = false;
  const counts = { ",": 0, ";": 0, "\t": 0 };
  for (const char of text) {
    if (char === '"') inQuotes = !inQuotes;
    if (inQuotes) continue;
    if (char === "\r" || char === "\n") break;
    if (char === "," || char === ";" || char === "\t") counts[char]++;
  }
  const most = Math.max(...Object.values(counts));
  const separator = counts[","] === most ? "," : counts[";"] === most ? ";" : "\t";
  const rows: string[][] = [];
  let row: string[] = [];
  let quoted = false;
  let truncated = false;
  let cell = "";
  const finish = () => {
    if (row.length < 50) row.push(cell);
    else truncated = true;
    cell = "";
  };
  for (let i = 0; i < text.length; i++) {
    if (rows.length >= 200) return { rows, truncated: true };
    const char = text.charAt(i);
    if (char === '"' && (quoted || cell === "")) {
      if (quoted && text[i + 1] === '"') {
        cell += '"';
        i++;
      } else quoted = !quoted;
    } else if (!quoted && char === separator) finish();
    else if (!quoted && (char === "\n" || char === "\r")) {
      finish();
      rows.push(row);
      row = [];
      if (char === "\r" && text[i + 1] === "\n") i++;
    } else cell += char;
  }
  if (row.length || cell || (text && !/[\r\n]$/.test(text))) {
    finish();
    rows.push(row);
  }
  return { rows, truncated };
}
