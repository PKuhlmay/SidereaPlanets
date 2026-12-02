import { describe, expect, it } from "vitest";
import type { DocPage } from "../docs/docs";
import { renderBody } from "../docs/docs";
import { docsNav, pager, pickImage, rewritePageLinks } from "../../../site/docs-render.ts";

const page = (slug: string, title: string, group: string, order: number): DocPage => ({ slug, title, group, order, body: "" });

// Two groups, so that the page between them has a neighbour in the other group on each side.
const pages: DocPage[] = [
  page("open", "Open a recording", "Getting started", 1),
  page("align", "Align & stack", "Getting started", 2),
  page("save", "Save the result", "Output", 3),
];

describe("rewritePageLinks", () => {
  it("turns an in-app page link into a real page below the site root", () => {
    const html = '<p>See <a href="#select-a-recording" data-page="select-a-recording">Select a recording</a>.</p>';
    expect(rewritePageLinks(html, "../../")).toBe('<p>See <a href="../../docs/select-a-recording/">Select a recording</a>.</p>');
  });

  it("rewrites every link of the page, not only the first", () => {
    const html = '<a href="#a" data-page="a">A</a> and <a href="#b-2" data-page="b-2">B</a>';
    expect(rewritePageLinks(html, "../../")).toBe('<a href="../../docs/a/">A</a> and <a href="../../docs/b-2/">B</a>');
  });

  it("rewrites the page links that renderBody of the app really produces", () => {
    expect(rewritePageLinks(renderBody("[Welcome](welcome)"), "../../")).toContain('href="../../docs/welcome/"');
  });

  it("leaves external links and plain anchors alone", () => {
    const html = '<a href="https://example.org/x">Out</a> <a href="#top">Top</a>';
    expect(rewritePageLinks(html, "../../")).toBe(html);
  });
});

describe("pickImage", () => {
  it("stops the build with the name of the image when there is no real picture", () => {
    expect(() => pickImage("before", () => false)).toThrow(/before/);
  });

  it("takes a png or webp when there is no jpg", () => {
    expect(pickImage("before", (file) => file === "before.png")).toBe("assets/before.png");
    expect(pickImage("before", (file) => file === "before.webp")).toBe("assets/before.webp");
  });

  it("prefers jpg over png over webp when several exist", () => {
    expect(pickImage("after", (file) => file === "after.jpg" || file === "after.png" || file === "after.webp")).toBe("assets/after.jpg");
    expect(pickImage("after", (file) => file === "after.png" || file === "after.webp")).toBe("assets/after.png");
  });

  it("only looks at files of the given name", () => {
    expect(() => pickImage("after", (file) => file === "before.jpg")).toThrow(/after/);
  });
});

describe("docsNav", () => {
  it("marks only the active page with aria-current", () => {
    const html = docsNav(pages, "../../", "align");
    expect(html).toContain('<li><a href="../../docs/align/" aria-current="page">Align &amp; stack</a></li>');
    expect(html).toContain('<li><a href="../../docs/open/">Open a recording</a></li>');
    expect(html).toContain('<li><a href="../../docs/save/">Save the result</a></li>');
    expect(html.match(/aria-current/g)).toHaveLength(1);
  });

  it("marks nothing when no page is active", () => {
    expect(docsNav(pages, "../", null)).not.toContain("aria-current");
  });

  it("lists the pages under the heading of their group", () => {
    const html = docsNav(pages, "../", null);
    expect(html).toContain("<h2>Getting started</h2><ul><li><a href=\"../docs/open/\">");
    expect(html).toContain("<h2>Output</h2><ul><li><a href=\"../docs/save/\">");
  });
});

describe("pager", () => {
  it("links the previous and the next page, also across a group boundary", () => {
    expect(pager(pages[1], pages, "../../")).toBe(
      '<nav class="pager" aria-label="Previous and next page">' +
        '<a class="prev" href="../../docs/open/" title="Open a recording">&lsaquo; Previous<span class="visually-hidden">: Open a recording</span></a>' +
        '<a class="next" href="../../docs/save/" title="Save the result">Next<span class="visually-hidden">: Save the result</span> &rsaquo;</a></nav>',
    );
  });

  it("has only a next link on the first page", () => {
    expect(pager(pages[0], pages, "../../")).toBe(
      '<nav class="pager" aria-label="Previous and next page"><span></span>' +
        '<a class="next" href="../../docs/align/" title="Align &amp; stack">Next<span class="visually-hidden">: Align &amp; stack</span> &rsaquo;</a></nav>',
    );
  });

  it("has only a previous link on the last page", () => {
    expect(pager(pages[2], pages, "../../")).toBe(
      '<nav class="pager" aria-label="Previous and next page">' +
        '<a class="prev" href="../../docs/align/" title="Align &amp; stack">&lsaquo; Previous<span class="visually-hidden">: Align &amp; stack</span></a></nav>',
    );
  });

  it("follows the order field, not the order of the list", () => {
    const shuffled = [pages[1], pages[2], pages[0]];
    expect(pager(pages[0], shuffled, "../../")).toContain('href="../../docs/align/" title="Align &amp; stack">Next<span class="visually-hidden">');
  });
});
