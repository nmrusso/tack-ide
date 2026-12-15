import { describe, expect, it } from "vitest";
import { sanitizeDocumentation } from "./documentationHtml";

/** The sanitized HTML as the document would hold it. */
function rendered(html: string): HTMLElement {
  const element = document.createElement("div");
  element.innerHTML = sanitizeDocumentation(html);
  return element;
}

describe("sanitizeDocumentation", () => {
  it("keeps text structure, lists, tables, emphasis, headings and web links", () => {
    const html =
      '<h2>Title</h2><p>One <em>two</em> <strong>three</strong> <del>four</del><br><code>five</code></p>' +
      '<blockquote><p>six</p></blockquote><hr><ol start="3"><li>seven</li></ol><ul><li>eight</li></ul>' +
      '<table><thead><tr><th align="right">nine</th></tr></thead><tbody><tr><td align="right">ten</td></tr></tbody></table>' +
      '<p><a href="https://example.com/docs?a=1&amp;b=2">eleven</a> <a href="http://example.com/" title="Site">twelve</a></p>';

    expect(sanitizeDocumentation(html)).toBe(html);
  });

  it("keeps the highlighting classes of code and no other class", () => {
    const html =
      '<pre><code class="language-ts"><span class="tok-variableName tok-definition fixed">a</span></code></pre>' +
      '<div class="fixed inset-0 z-50">overlay</div><span class="cm-tooltip">b</span>';

    expect(sanitizeDocumentation(html)).toBe(
      '<pre><code><span class="tok-variableName tok-definition">a</span></code></pre>' +
        "<div>overlay</div><span>b</span>",
    );
  });

  it.each([
    ["meta refresh", '<meta http-equiv="refresh" content="0;url=https://evil.example/">', "meta"],
    ["base", '<base href="https://evil.example/">', "base"],
    ["link", '<link rel="stylesheet" href="https://evil.example/x.css">', "link"],
    ["style", "<style>body{display:none}</style>", "style"],
    ["script", "<script>window.hacked = true</script>", "script"],
    ["iframe", '<iframe src="https://evil.example/"></iframe>', "iframe"],
    ["object", '<object data="https://evil.example/"></object>', "object"],
    ["embed", '<embed src="https://evil.example/">', "embed"],
    ["image", '<img src="https://evil.example/x.png" onerror="alert(1)">', "img"],
    ["form", '<form action="https://evil.example/"><p>kept</p></form>', "form"],
    ["controls", '<input name="token"><button>Go</button><textarea></textarea><select></select>', "input,button,textarea,select"],
    ["svg link", '<svg><a href="https://evil.example/"><text>x</text></a></svg>', "svg"],
    ["math", '<math><mtext><img src="x"></mtext></math>', "math,img"],
    ["template", "<template><form></form></template>", "template"],
  ])("drops %s", (_name, html, selector) => {
    expect(rendered(`<p>before</p>${html}<p>after</p>`).querySelector(selector)).toBeNull();
    expect(rendered(`<p>before</p>${html}<p>after</p>`).textContent).toMatch(/^before.*after$/);
  });

  it("drops styles, handlers, ids, names, targets and data attributes", () => {
    const element = rendered(
      '<div style="position:fixed;inset:0" onclick="alert(1)" id="root" name="root" data-x="1" aria-label="x" role="dialog">text</div>' +
        '<a href="https://example.com/" target="_blank" ping="https://evil.example/" onclick="alert(1)" style="color:red">link</a>',
    );

    expect(element.innerHTML).toBe('<div>text</div><a href="https://example.com/">link</a>');
  });

  it.each([
    "javascript:alert(1)",
    "JaVaScRiPt:alert(1)",
    "java\nscript:alert(1)",
    "data:text/html,<form></form>",
    "file:///etc/passwd",
    "command:run",
    "mailto:a@example.com",
    "//evil.example/",
    "/relative",
    "other.md",
    "#anchor",
  ])("keeps the text of a link to %j without its address", (href) => {
    const link = document.createElement("a");
    link.setAttribute("href", href);
    link.textContent = "text";

    const element = rendered(link.outerHTML);

    expect(element.textContent).toBe("text");
    expect(element.querySelector("[href]")).toBeNull();
  });
});
