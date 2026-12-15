/**
 * Whether a Markdown text is cheap enough to parse and draw at once, decided before parsing by one
 * pass over it (TECHNICAL.md §5, Markdown limits).
 *
 * The Markdown libraries run on the window's only thread, recurse once or more per nesting level, and
 * for some constructs take time that grows with the square of how many there are in one place. The
 * pass does not parse: it counts what those costs depend on, always at or above what the libraries
 * will find, so no way of writing the text hides work from it.
 */

/** A document's most characters: what its plain length alone costs. */
export const MAX_MARKDOWN_LENGTH = 300_000;
/**
 * The most characters with no blank line between them: the parser's time for one run of text stops
 * growing in step with its length about here, whatever it says. Shorter ones count by their square,
 * so a text may have one this long or four half as long.
 */
export const MAX_MARKDOWN_BLOCK_LENGTH = 80_000;
/** The most quotes and lists inside each other, counting two columns of indentation as one level. */
export const MAX_MARKDOWN_NESTING = 40;
/** The most pieces to build: lines, list items, quotes, table cells, emphasis marks and brackets. */
export const MAX_MARKDOWN_PIECES = 25_000;
/**
 * The most work that grows with a square: the marks of one paragraph are matched against each other,
 * so each paragraph adds its marks squared (2,000 marks in one reach it). Items inside other items,
 * with no blank line between them, count by half.
 */
export const MAX_MARKDOWN_SQUARED_WORK = 4_000_000;
/** The most characters links may repeat from their definitions (`[a]` copies what `[a]: …` says). */
export const MAX_MARKDOWN_REPEATED_LENGTH = 50_000_000;

/** A one-line text's (a task's label) most characters: a list draws hundreds of them at once. */
export const MAX_INLINE_MARKDOWN_LENGTH = 1_000;
/** The most emphasis marks, brackets and backticks in a one-line text. */
export const MAX_INLINE_MARKDOWN_MARKS = 80;

/** Lines inside open quotes and lists cost one more piece per this many levels. */
const LEVELS_PER_PIECE = 4;
/** From this many columns on, a line may be code or the rest of a paragraph, whatever it starts with. */
const CODE_INDENT = 4;

const TAB = 9;
const LINE_FEED = 10;
const CARRIAGE_RETURN = 13;
const SPACE = 32;
const BANG = 33;
const DOUBLE_QUOTE = 34;
const HASH = 35;
const AMPERSAND = 38;
const SINGLE_QUOTE = 39;
const PAREN_OPEN = 40;
const PAREN_CLOSE = 41;
const ASTERISK = 42;
const PLUS = 43;
const DASH = 45;
const DOT = 46;
const DIGIT_0 = 48;
const DIGIT_9 = 57;
const COLON = 58;
const LESS = 60;
const EQUALS = 61;
const GREATER = 62;
const QUESTION = 63;
const BRACKET_OPEN = 91;
const BRACKET_CLOSE = 93;
const BACKSLASH = 92;
const CARET = 94;
const UNDERSCORE = 95;
const BACKTICK = 96;
const PIPE = 124;
const TILDE = 126;
const BYTE_ORDER_MARK = 0xfeff;

const isDigit = (code: number) => code >= DIGIT_0 && code <= DIGIT_9;
const isLineEnd = (code: number) => code === LINE_FEED || code === CARRIAGE_RETURN;
/** `NaN` (past the end of the text) counts as a space, as it does for the parser. */
const isSpace = (code: number) => code === SPACE || code === TAB || isLineEnd(code) || Number.isNaN(code);
const isWord = (code: number) => isDigit(code) || (code >= 65 && code <= 90) || (code >= 97 && code <= 122);

/** Where a line's quotes, list markers and footnote labels end, and what they were. */
interface LinePrefix {
  end: number;
  /** Quotes, list items and footnotes the line opens or continues. */
  openers: number;
  quotes: number;
  footnotes: number;
  /** Columns before the last of them. */
  indent: number;
  /** Columns before the first character that is not a space. */
  firstColumn: number;
}

/** The end of the list marker or footnote label at `at`, or `at` when there is none. */
function markerEnd(text: string, at: number): number {
  const code = text.charCodeAt(at);
  if (code === DASH || code === PLUS || code === ASTERISK) return isSpace(text.charCodeAt(at + 1)) ? at + 1 : at;
  if (isDigit(code)) {
    let end = at + 1;
    while (end - at < 10 && isDigit(text.charCodeAt(end))) end += 1;
    const closing = text.charCodeAt(end);
    return (closing === DOT || closing === PAREN_CLOSE) && isSpace(text.charCodeAt(end + 1)) ? end + 1 : at;
  }
  if (code === BRACKET_OPEN && text.charCodeAt(at + 1) === CARET) {
    let end = at + 2;
    while (!isSpace(text.charCodeAt(end)) && text.charCodeAt(end) !== BRACKET_CLOSE) end += 1;
    return text.charCodeAt(end) === BRACKET_CLOSE && text.charCodeAt(end + 1) === COLON ? end + 2 : at;
  }
  return at;
}

function readPrefix(text: string, start: number): LinePrefix {
  const prefix: LinePrefix = { end: start, openers: 0, quotes: 0, footnotes: 0, indent: 0, firstColumn: 0 };
  let columns = 0;
  for (let at = start; ; ) {
    const code = text.charCodeAt(at);
    if (code === SPACE || code === TAB) {
      columns += code === TAB ? 4 : 1;
      at += 1;
      continue;
    }
    if (prefix.openers === 0) prefix.firstColumn = columns;
    const end = code === GREATER ? at + 1 : markerEnd(text, at);
    if (end === at) {
      prefix.end = at;
      return prefix;
    }
    prefix.openers += 1;
    if (code === GREATER) prefix.quotes += 1;
    if (code === BRACKET_OPEN) prefix.footnotes += 1;
    prefix.indent = columns;
    at = end;
  }
}

/** What one line adds: the marks the parser may pair, and the shape of the line. */
interface LineMarks {
  end: number;
  marks: number;
  brackets: number;
  pipes: number;
  /** The other characters that start something (code, tags, entities, escapes, heading ends). */
  starts: number;
  /** The squares of the underscores inside each word (a long address is checked once per underscore). */
  wordWork: number;
  /** Only `|`, `:`, `-` and spaces, with a dash: it may make the line before it a table's header. */
  isTableRule: boolean;
  /** Only `=` or only `-`: it may make the lines before it a heading. */
  isUnderline: boolean;
  definesLink: boolean;
  /** A quote or parenthesis after a space: a definition's title may start here and go on for lines. */
  opensTitle: boolean;
}

function readMarks(text: string, start: number): LineMarks {
  const line: LineMarks = {
    end: start,
    marks: 0,
    brackets: 0,
    pipes: 0,
    starts: 0,
    wordWork: 0,
    isTableRule: true,
    isUnderline: true,
    definesLink: false,
    opensTitle: false,
  };
  let dashes = 0;
  let equals = 0;
  let others = 0;
  let wordUnderscores = 0;
  let at = start;
  for (; at < text.length; at += 1) {
    const code = text.charCodeAt(at);
    if (isLineEnd(code)) break;
    if (code === SPACE || code === TAB) {
      line.wordWork += wordUnderscores * wordUnderscores;
      wordUnderscores = 0;
    } else if (code === DASH) dashes += 1;
    else if (code === EQUALS) equals += 1;
    else if (code === PIPE) line.pipes += 1;
    else if (code !== COLON) {
      others += 1;
      if (code === ASTERISK || code === UNDERSCORE || code === TILDE) {
        const before = text.charCodeAt(at - 1);
        let end = at + 1;
        while (text.charCodeAt(end) === code) end += 1;
        const after = text.charCodeAt(end);
        if (code === UNDERSCORE && isWord(before) && isWord(after)) wordUnderscores += end - at;
        else if (!isSpace(before) || !isSpace(after)) line.marks += end - at;
        at = end - 1;
      } else if (code === BRACKET_OPEN || code === BRACKET_CLOSE) {
        line.marks += 1;
        line.brackets += 1;
        if (code === BRACKET_CLOSE && text.charCodeAt(at + 1) === COLON) line.definesLink = true;
      } else if (code === AMPERSAND || code === BACKSLASH) {
        line.starts += 1;
      } else if (code === BACKTICK || code === HASH) {
        // A run of them is one start.
        if (text.charCodeAt(at - 1) !== code) line.starts += 1;
      } else if (code === LESS) {
        line.starts += 1;
        const next = text.charCodeAt(at + 1);
        // A comment, declaration or instruction with no end is looked for up to the paragraph's end.
        if (next === BANG || next === QUESTION) line.marks += 1;
      } else if (code === DOUBLE_QUOTE || code === SINGLE_QUOTE || code === PAREN_OPEN) {
        line.opensTitle ||= at === start || isSpace(text.charCodeAt(at - 1));
      }
    }
  }
  line.end = at;
  line.wordWork += wordUnderscores * wordUnderscores;
  line.isTableRule = others === 0 && equals === 0 && dashes > 0;
  line.isUnderline = others === 0 && line.pipes === 0 && dashes === 0 !== (equals === 0);
  return line;
}

export interface MarkdownWork {
  /** The length of the one block that would cost as much as all of them. */
  blockLength: number;
  nesting: number;
  pieces: number;
  squared: number;
  repeated: number;
}

/** What parsing and drawing `text` costs, at most. */
export function measureMarkdown(text: string): MarkdownWork {
  let squaredLengths = 0;
  let nesting = 0;
  let pieces = 0;
  let squared = 0;
  let brackets = 0;
  let longestDefinition = 0;
  /** Quotes, headings by underline and footnotes: each is matched against what came before it. */
  let matched = 0;
  // The paragraph (or table, or anything with no blank line inside) being read.
  let blockStart = 0;
  let blockMarks = 0;
  let nestedItems = 0;
  let tableColumns = 0;
  // The link definition being read: to the next one, unless a title it may have opened goes past it.
  let definitionStart: number | null = null;
  let opensTitle = false;
  let openNesting = 0;
  let afterBlank = true;
  let afterQuote = false;

  const endDefinition = (end: number) => {
    if (definitionStart !== null) longestDefinition = Math.max(longestDefinition, end - definitionStart);
    definitionStart = null;
    opensTitle = false;
  };
  const endBlock = (end: number) => {
    squared += blockMarks * blockMarks;
    blockMarks = 0;
    endDefinition(end);
  };

  for (let at = text.charCodeAt(0) === BYTE_ORDER_MARK ? 1 : 0; at < text.length; ) {
    const prefix = readPrefix(text, at);
    const line = readMarks(text, prefix.end);
    const isEmpty = line.end === prefix.end;
    const onlyQuotes = prefix.openers === prefix.quotes;
    const isBlank = isEmpty && onlyQuotes && (prefix.quotes === 0 || prefix.indent < CODE_INDENT);

    if (prefix.openers > 0) {
      const levels = prefix.openers + Math.floor(prefix.indent / 2);
      nesting = Math.max(nesting, levels);
      openNesting = Math.max(openNesting, levels);
      nestedItems += prefix.openers - (prefix.firstColumn > 1 ? 0 : 1);
    } else if (afterBlank && !isBlank && prefix.firstColumn === 0) {
      openNesting = 0;
    }
    if (prefix.quotes > 0 && !afterQuote) matched += 1;
    matched += prefix.footnotes + (line.isUnderline ? 1 : 0);

    const startsItem = prefix.openers > 0 && prefix.quotes === 0 && prefix.footnotes === 0 && !isEmpty;
    const isBullet = startsItem && prefix.firstColumn < CODE_INDENT && !isDigit(text.charCodeAt(at + prefix.firstColumn));
    if (isBlank) {
      endBlock(at);
      squaredLengths += (at - blockStart) ** 2;
      squared += (nestedItems / 2) ** 2;
      nestedItems = 0;
      blockStart = line.end;
      tableColumns = 0;
    } else if (isBullet) {
      endBlock(at);
    }
    if (line.isTableRule) tableColumns = Math.max(tableColumns, line.pipes + 1);
    blockMarks += line.marks;
    if (line.definesLink) {
      if (!opensTitle) endDefinition(at);
      definitionStart ??= at;
    }
    opensTitle ||= definitionStart !== null && line.opensTitle;
    brackets += line.brackets;
    squared += line.wordWork;
    pieces += 1 + prefix.openers + line.marks + line.starts + Math.max(line.pipes, tableColumns) + Math.floor(openNesting / LEVELS_PER_PIECE);

    afterBlank = isBlank;
    afterQuote = prefix.quotes > 0;
    at = line.end + (text.charCodeAt(line.end) === CARRIAGE_RETURN && text.charCodeAt(line.end + 1) === LINE_FEED ? 2 : 1);
  }
  endBlock(text.length);
  squaredLengths += (text.length - blockStart) ** 2;
  squared += (nestedItems / 2) ** 2;
  return { blockLength: Math.sqrt(squaredLengths), nesting, pieces, squared: squared + matched * matched, repeated: longestDefinition * brackets };
}

/** The most of each cost a parser is given. */
export interface MarkdownLimits extends MarkdownWork {
  length: number;
}

/** What the Markdown view's parser (micromark) gets through in under a second. */
const DOCUMENT_LIMITS: MarkdownLimits = {
  length: MAX_MARKDOWN_LENGTH,
  blockLength: MAX_MARKDOWN_BLOCK_LENGTH,
  nesting: MAX_MARKDOWN_NESTING,
  pieces: MAX_MARKDOWN_PIECES,
  squared: MAX_MARKDOWN_SQUARED_WORK,
  repeated: MAX_MARKDOWN_REPEATED_LENGTH,
};

/** Whether a text can be shown as Markdown without holding the window; another parser brings its own `limits`. */
export function isMarkdownWithinLimits(text: string, limits: MarkdownLimits = DOCUMENT_LIMITS): boolean {
  if (text.length > limits.length) return false;
  const work = measureMarkdown(text);
  return (
    work.blockLength <= limits.blockLength &&
    work.nesting <= limits.nesting &&
    work.pieces <= limits.pieces &&
    work.squared <= limits.squared &&
    work.repeated <= limits.repeated
  );
}

/** Every emphasis mark, bracket and backtick of `text`, whether or not the parser would pair it. */
function countMarks(text: string): number {
  return text.length - text.replace(/[*_~`[\]]/g, "").length;
}

/** Whether a one-line text can be shown as Markdown in a list of hundreds of them. */
export function isInlineMarkdownWithinLimits(text: string): boolean {
  return text.length <= MAX_INLINE_MARKDOWN_LENGTH && countMarks(text) <= MAX_INLINE_MARKDOWN_MARKS;
}
