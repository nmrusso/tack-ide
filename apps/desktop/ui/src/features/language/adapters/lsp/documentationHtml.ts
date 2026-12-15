import createDOMPurify, { type Config } from "dompurify";

/** Text structure, code, lists, tables, emphasis and links: what Markdown itself produces, less images. */
const ALLOWED_TAGS = [
  ..."p div span br hr h1 h2 h3 h4 h5 h6 blockquote".split(" "),
  ..."pre code kbd samp var".split(" "),
  ..."ul ol li dl dt dd".split(" "),
  ..."table caption thead tbody tfoot tr th td".split(" "),
  ..."em strong b i u s del ins mark small sub sup".split(" "),
  "a",
];

const CONFIG: Config = {
  ALLOWED_TAGS,
  ALLOWED_ATTR: ["href", "title", "class", "align", "colspan", "rowspan", "start"],
  ALLOW_ARIA_ATTR: false,
  ALLOW_DATA_ATTR: false,
  ALLOWED_URI_REGEXP: /^https?:\/\//i,
  // DOMPurify tests every other attribute's value as an address too, unless it is named here.
  ADD_URI_SAFE_ATTR: ["align", "colspan", "rowspan", "start"],
};

/** The classes `classHighlighter` gives highlighted code (`tokens.css` colors them). */
const HIGHLIGHT_CLASS = /^tok-\w+$/;

/** Its own instance: DOMPurify's hooks apply to every use of the instance they are added to. */
const purifier = createDOMPurify(window);

// Any other class could be one of the app's own utilities (`fixed inset-0`): an overlay without a style.
purifier.addHook("uponSanitizeAttribute", (_element, attribute) => {
  if (attribute.attrName !== "class") return;
  attribute.attrValue = attribute.attrValue
    .split(/\s+/)
    .filter((name) => HIGHLIGHT_CLASS.test(name))
    .join(" ");
  if (!attribute.attrValue) attribute.keepAttr = false;
});

/**
 * Documentation from a language server, as HTML that is safe to show in the app's window. The server
 * copies it from comments in the opened repository, and lsp-client's Markdown keeps raw HTML, so only
 * an allow-list gets through: no forms, embeds, images, styles, handlers or ids, and links only to
 * http(s) addresses (any other link keeps its text).
 */
export function sanitizeDocumentation(html: string): string {
  return purifier.sanitize(html, CONFIG);
}
