/**
 * The file paths printed as plain text in a terminal, as links. A long path covers several rows: the
 * terminal wrapped it, or the CLI cut it itself, with a new line and its own indent, border or margin.
 * Claude Code cuts at the full width; Codex after a `/` or a `-`, before it. Nothing in the buffer tells
 * such a cut from two lines of text, so joining those rows is a guess, made only when the next piece
 * would not have fitted and the two rows do not read as two paths.
 */

/** A row of the terminal: its text, one entry per column (`""` under the second half of a wide character). */
export interface ScreenRow {
  cells: readonly string[];
  /** The terminal wrapped the row above into this one. */
  isWrapped: boolean;
}

/** A column and a row, both from 0. */
export interface ScreenPoint {
  x: number;
  y: number;
}

export interface PathLink {
  /** The whole path, with its `:line:column` when it has one. */
  text: string;
  /** Its first and last character; the rows between are covered whole. */
  start: ScreenPoint;
  end: ScreenPoint;
}

/** How many rows above and below the one asked for a path may cover. */
const REACH = 8;
/** The columns a CLI may leave free at the end of a full row. */
const MARGIN = 4;
/** How much deeper the rows after a cut may start (the width of a bullet or a number). */
const MAX_INDENT = 8;

const BORDER = /[│┃║▌▎▏]/;
const QUOTES = "[\"'`]";
const ROOT = String.raw`(?:file:\/\/\/|[a-z]:[\\/]|~?\/|\.{1,2}[\\/])`;
const POSITION = String.raw`(?::\d+(?::\d+)?)?`;
const WEB_ADDRESS = /https?:\/\/[^\s"'`<>]+/gi;
/** A letter of any language (its accents may be characters of their own), a digit or `_`. */
const LETTER = String.raw`\p{L}\p{M}\p{N}_`;
/** What a name is made of anywhere; `#` and brackets too, but a path does not start with a `#`. */
const PLAIN = String.raw`${LETTER}.@+\-`;
/** Brackets only in pairs, so `(docs/a.md)` and `[x](docs/a.md)` keep theirs out. */
const PAIR = String.raw`\([${PLAIN}#]*\)|\[[${PLAIN}#]*\]`;
const NAME = `(?:[${PLAIN}#]|${PAIR})+`;
/** A folder or a file named after a pair of brackets (`(auth)/a.tsx`, `[slug].tsx`), or any name. */
const FIRST_NAME = String.raw`(?:[${PLAIN}]|(?:${PAIR})(?=[\\/.]))(?:${NAME})?`;
/**
 * Where a path may start: at the edge of the text or after a space, an opening bracket or quote or a
 * separator, never after another character. In the middle of a longer path (`/tmp/a,b.png`), a
 * separator is part of a name the rule does not know, unless an extension ended a path before it.
 */
const STARTS = String.raw`(?<=^|[\s\p{Ps}\p{Pi}"'${"`"}=,;|<>¿¡→⇒…–—•·─-╿、，。：；])(?:(?<=\]\()|(?<![\\/][^\s.]*[^\s\\/]))`;
const PLAIN_PATH = new RegExp(
  String.raw`${STARTS}(?:${ROOT}${NAME}|${FIRST_NAME})(?:[\\/]${NAME})*\.\w{1,10}${POSITION}(?=$|[\s,;"'${"`"}\p{Pe}\p{Pf}]|[.:!?](?:[\s\p{Pe}\p{Pf}]|$))`,
  "giu",
);
/** The start of a path that may hold spaces: a root, or a folder. */
const QUOTED_START = String.raw`(?:${ROOT}|${FIRST_NAME}[\\/])`;
/** In quotes a path may hold spaces, when it starts like one. */
const QUOTED_PATH = new RegExp(
  String.raw`(?<=^|[\s\(\[:=])(${QUOTES})(${QUOTED_START}[^"'${"`"}<>\|*?]*\.\w{1,10}${POSITION})\1`,
  "giu",
);
/** A quote that opens such a path and is still open at the end of the text. */
const OPEN_QUOTE = new RegExp(String.raw`(?:^|[\s\(\[:=])${QUOTES}${QUOTED_START}[^"'${"`"}<>\|*?]*$`, "iu");
/** `cat docs/a.md docs/b.md`: a path that ends before a space, so the quotes hold more than one thing. */
const ENDS_INSIDE = /\.[a-z]\w{0,9}(?::\d+)*\s/i;

/** Extensions that end a path for sure: a row that ends with one is not cut in the middle of a name. */
const KNOWN_EXTENSION = new RegExp(
  String.raw`[^\\/]\.(?:${[
    "avif|bmp|gif|ico|jpe?g|png|svg|webp|pdf|mdx?|txt|log|csv|tsv|docx?|xlsx?|pptx?|zip|gz|tar|tgz",
    "html?|css|scss|less|vue|svelte|astro|[cm]?[jt]s|[jt]sx|jsonc?|json5|jsonl|ya?ml|toml|xml|ini|conf|cfg|env|lock",
    "py|rb|rs|go|java|kts?|swift|cc|cpp|hpp|cs|php|sql|sh|bash|zsh|fish|ps1|bat|cmd",
  ].join("|")})${POSITION}$`,
  "i",
);
const STARTS_ANEW = /^(?:~[\\/]|\.{1,2}[\\/]|[a-z]:[\\/]|file:|https?:)/i;
const LIST_MARK = /^(?:[^\p{L}\p{M}\p{N}_]+|\d+[.)])$/u;
/** The end of a row a CLI cut after a `/` or a `-` of a path, and the start of one that goes on with it. */
const BROKE_IN_PATH = new RegExp(String.raw`[${LETTER}+#\)\]][\\/\-]$`, "u");
const GOES_ON = new RegExp(String.raw`^[${LETTER}.@+#\(\)\[\]:\\/~\-]`, "u");
const CLOSING = /[.,;:!?)\]"'`]+$/;

/** The text between two borders of a row (or its edges), without the spaces around it. */
interface Piece {
  y: number;
  /** The columns between the borders: `[from, to)`. */
  from: number;
  to: number;
  /** The columns the text takes: `[start, end)`. */
  start: number;
  end: number;
  cells: readonly string[];
  isWrapped: boolean;
  /** Something is written on its row beyond its borders (a table's other columns). */
  hasNeighbours: boolean;
}

const textOf = (piece: Piece, from = piece.start, to = piece.end) => piece.cells.slice(from, to).join("");

function piecesOf(row: ScreenRow, y: number): Piece[] {
  const { cells, isWrapped } = row;
  const pieces: Piece[] = [];
  let from = 0;
  for (let to = 0; to <= cells.length; to += 1) {
    if (to < cells.length && !BORDER.test(cells[to] ?? "")) continue;
    let start = from;
    let end = to;
    while (start < end && cells[start] === " ") start += 1;
    while (end > start && cells[end - 1] === " ") end -= 1;
    if (start < end) pieces.push({ y, from, to, start, end, cells, isWrapped, hasNeighbours: false });
    from = to + 1;
  }
  if (pieces.length > 1) for (const piece of pieces) piece.hasNeighbours = true;
  return pieces;
}

/** The first folder of a path, `undefined` when it has none. */
const firstFolder = (path: string) => /^["'`([]*[\\/]?([^\\/]+)[\\/]/.exec(path)?.[1];

/** Two texts that read as two paths, not as the halves of one. */
function areTwoPaths(head: string, tail: string): boolean {
  const next = tail.replace(CLOSING, "");
  if (next === "" || LIST_MARK.test(tail) || STARTS_ANEW.test(next)) return true;
  const folder = firstFolder(next);
  if (folder !== undefined && folder === firstFolder(head)) return true;
  if (!KNOWN_EXTENSION.test(head)) return false;
  if (next.startsWith(":") || (/:\d+$/.test(head) && /^\d/.test(next))) return false;
  // `cart.ts` + `x`: the extension itself was cut, or the path was over.
  return /[\\/]/.test(next) || /\.\w/.test(next) || !KNOWN_EXTENSION.test(head + next);
}

/** What a CLI put between two rows it cut a path into (nothing, or the space it cut at); `null`: it cut none there. */
function cutBetween(above: Piece, below: Piece, textAbove: string): "" | " " | null {
  if (below.start < above.start || below.start - above.start > MAX_INDENT) return null;
  const width = above.to - MARGIN;
  const head = /\S*$/.exec(textAbove)?.[0] ?? "";
  const tail = /^\S*/.exec(textOf(below))?.[0] ?? "";
  // A CLI cuts a word anywhere only when it is wider than a whole row.
  const filled = above.end >= width && head.length + tail.length > above.end - below.start;
  const next = /^.*?[\\/-](?!\d)/.exec(tail)?.[0] ?? tail;
  const brokeInPath = BROKE_IN_PATH.test(head) && above.end + next.length > width;
  if ((filled || brokeInPath) && GOES_ON.test(tail) && !areTwoPaths(head, tail)) return "";
  if (OPEN_QUOTE.test(textAbove) && above.end + 1 + tail.length > width) return " ";
  return null;
}

/** Rows read as one text, and where each of its characters is. */
interface Run {
  text: string;
  places: { x: number; piece: Piece }[];
  /** The places in the text where a row a CLI cut goes on: joined by guess. */
  guesses: number[];
}

function append(run: Run, piece: Piece, from: number, to: number): void {
  for (let x = from; x < to; x += 1) {
    const cell = piece.cells[x] ?? "";
    run.text += cell;
    while (run.places.length < run.text.length) run.places.push({ x, piece });
  }
}

/** The rows around `piece` that may hold one path with it, joined from the top down. */
function runsThrough(pieces: readonly Piece[]): Run[] {
  const runs: Run[] = [];
  let previous: Piece | undefined;
  for (const piece of pieces) {
    const run = runs.at(-1);
    if (run && previous && piece.isWrapped) {
      append(run, previous, previous.end, previous.cells.length);
      append(run, piece, 0, piece.end);
    } else {
      const between = run && previous ? cutBetween(previous, piece, run.text) : null;
      if (run && previous && between !== null) {
        if (between) {
          run.text += between;
          run.places.push({ x: previous.end - 1, piece: previous });
        }
        run.guesses.push(run.text.length);
        append(run, piece, piece.start, piece.end);
      } else {
        const started: Run = { text: "", places: [], guesses: [] };
        append(started, piece, piece.start, piece.end);
        runs.push(started);
      }
    }
    previous = piece;
  }
  return runs;
}

interface Span {
  from: number;
  /** Past its last character. */
  to: number;
}

const overlaps = (spans: readonly Span[], span: Span) => spans.some((other) => other.from < span.to && span.from < other.to);

function pathsIn(text: string): { paths: Span[]; addresses: Span[] } {
  const spanOf = (match: RegExpExecArray, group = match[0], offset = 0): Span => ({
    from: match.index + offset,
    to: match.index + offset + group.length,
  });
  const addresses = Array.from(text.matchAll(WEB_ADDRESS), (match) => spanOf(match));
  const paths: Span[] = [];
  for (const match of text.matchAll(QUOTED_PATH)) {
    const path = match[2] ?? "";
    if (/\s/.test(path) && (ENDS_INSIDE.test(path) || /^[^\\/]*\s/.test(path))) continue;
    paths.push(spanOf(match, path, 1));
  }
  for (const match of text.matchAll(PLAIN_PATH)) {
    const span = spanOf(match);
    if (!overlaps(paths, span) && !overlaps(addresses, span)) paths.push(span);
  }
  return { paths: paths.sort((a, b) => a.from - b.from), addresses };
}

/** The links of a run on row `y`. A guess no path (or web address) goes over was no cut: its rows are read apart. */
function linksOfRun(run: Run, y: number): PathLink[] {
  const { paths, addresses } = pathsIn(run.text);
  const isCut = (at: number) => [...paths, ...addresses].some(({ from, to }) => from < at && at < to);
  const wrong = run.guesses.find((at) => !isCut(at));
  if (wrong !== undefined) {
    const part = (from: number, to: number): Run => ({
      text: run.text.slice(from, to),
      places: run.places.slice(from, to),
      guesses: run.guesses.filter((at) => at > from && at < to).map((at) => at - from),
    });
    return [part(0, wrong), part(wrong, run.text.length)].flatMap((rows) => linksOfRun(rows, y));
  }
  return paths.flatMap(({ from, to }) => {
    const places = run.places.slice(from, to);
    // In a table the rows between would cover its other columns: each row has its own link.
    const inTable = places.some(({ piece }) => piece.hasNeighbours);
    const shown = inTable ? places.filter(({ piece }) => piece.y === y) : places;
    const first = shown[0];
    const last = shown.at(-1);
    if (!first || !last || first.piece.y > y || last.piece.y < y) return [];
    return [{ text: run.text.slice(from, to), start: { x: first.x, y: first.piece.y }, end: { x: last.x, y: last.piece.y } }];
  });
}

/** Whether a path may go on from one piece to the other, at a glance (`cutBetween` decides). */
function mayGoOn(above: Piece, below: Piece): boolean {
  if (below.isWrapped) return true;
  const word = /^\S*/.exec(textOf(below))?.[0] ?? "";
  return above.end + 1 + word.length > above.to - MARGIN;
}

/** The links on row `y`, each with the whole path though it covers more rows. `rowAt` gives a row by its number. */
export function linksOfRow(rowAt: (y: number) => ScreenRow | undefined, columns: number, y: number): PathLink[] {
  const pieces = (row: number): Piece[] => {
    const found = rowAt(row);
    return found ? piecesOf(found, row) : [];
  };
  /** The piece that would go on with `piece` on the row above (-1) or below (1). */
  const next = (piece: Piece, step: -1 | 1): Piece | undefined => {
    const candidates = pieces(piece.y + step);
    const wrapped = step === 1 ? candidates[0]?.isWrapped : piece.isWrapped;
    const other = wrapped
      ? step === 1 ? (piece.to === columns ? candidates[0] : undefined) : candidates.at(-1)
      : candidates.find(({ from, to }) => from === piece.from && to === piece.to);
    if (!other) return undefined;
    return (step === 1 ? mayGoOn(piece, other) : mayGoOn(other, piece)) ? other : undefined;
  };
  return pieces(y).flatMap((piece) => {
    const rows = [piece];
    for (let above = next(piece, -1), n = 0; above && n < REACH; above = next(above, -1), n += 1) rows.unshift(above);
    for (let below = next(piece, 1), n = 0; below && n < REACH; below = next(below, 1), n += 1) rows.push(below);
    return runsThrough(rows)
      .filter((run) => run.places.some((place) => place.piece.y === y))
      .flatMap((run) => linksOfRun(run, y));
  });
}
