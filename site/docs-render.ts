// The pure parts of the docs rendering, kept apart from build.ts (which writes files when it is imported) so that tests can reach them.
import { groupPages, type DocPage } from "../app/src/docs/docs.ts";
import { escapeHtml } from "./layout.ts";

// The app links pages as "#slug"; on the site they are real pages below `base` (the path from the page to the site root).
export function rewritePageLinks(html: string, base: string): string {
  return html.replace(/<a href="#([a-z0-9-]+)" data-page="[a-z0-9-]+">/g, `<a href="${base}docs/$1/">`);
}

// The picture of the given name in site/assets, as jpg, png or webp in that order. `exists` tells whether a file of site/assets is
// there. A missing picture stops the build, so CI and the Pages deploy fail instead of publishing a broken image.
export function pickImage(name: string, exists: (file: string) => boolean): string {
  for (const ext of ["jpg", "png", "webp"]) {
    if (exists(`${name}.${ext}`)) return `assets/${name}.${ext}`;
  }
  throw new Error(`site/assets/${name}.jpg, .png or .webp is missing`);
}

export function docsNav(pages: DocPage[], base: string, activeSlug: string | null): string {
  const groups = groupPages(pages)
    .map((group) => {
      const items = group.pages
        .map((p) => {
          const current = p.slug === activeSlug ? ' aria-current="page"' : "";
          return `<li><a href="${base}docs/${p.slug}/"${current}>${escapeHtml(p.title)}</a></li>`;
        })
        .join("");
      return `<h2>${escapeHtml(group.name)}</h2><ul>${items}</ul>`;
    })
    .join("");
  return `<nav class="docs-nav" aria-label="Documentation">${groups}</nav>`;
}

// Previous and next page in the order of the whole list, across the group boundaries. The first page has no previous link and the
// last one no next link. Like in the app the links read "‹ Previous" and "Next ›"; the title of the page is in the tooltip and for
// screen readers.
export function pager(page: DocPage, pages: DocPage[], base: string): string {
  const ordered = groupPages(pages).flatMap((g) => g.pages);
  const index = ordered.findIndex((p) => p.slug === page.slug);
  const prev = ordered[index - 1];
  const next = ordered[index + 1];
  return `<nav class="pager" aria-label="Previous and next page">${
    prev ? `<a class="prev" href="${base}docs/${prev.slug}/" title="${escapeHtml(prev.title)}">&lsaquo; Previous<span class="visually-hidden">: ${escapeHtml(prev.title)}</span></a>` : "<span></span>"
  }${next ? `<a class="next" href="${base}docs/${next.slug}/" title="${escapeHtml(next.title)}">Next<span class="visually-hidden">: ${escapeHtml(next.title)}</span> &rsaquo;</a>` : ""}</nav>`;
}
