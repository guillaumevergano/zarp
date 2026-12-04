# Writing a post for the Zarp blog

This folder holds the sources of the English blog at <https://zarp-app.com/blog/>. It is not
deployed as is: `script/build_blog.mjs` turns every post into a page when the website is
deployed (`script/deploy_website`). **This file is the contract**: a post that breaks one of
the rules below stops the build (`node script/build_blog.mjs --check` says which one).

## One file = one post

```
website/blog/posts/YYYY-MM-DD-slug.md
```

- `YYYY-MM-DD` is the publication date. It must be the same as `date` in the front matter.
- `slug` is the post's address: the page is `https://zarp-app.com/blog/<slug>/`. Lower-case
  ASCII letters and digits, words separated by single hyphens (`[a-z0-9]+(-[a-z0-9]+)*`), in
  English, 3 to 8 words, no stop words you don't need (`zarp-vs-warp`, not
  `a-comparison-of-the-zarp-and-the-warp-terminals`). Two posts can't share a slug.
- **Never rename a published post's file**: its address would change and every link to it would
  break. To correct a post, edit it and set `updated`.

## Front matter

The file starts with a block between two `---` lines. One `key: value` per line; quote a value that
contains a colon or a `#` (`"…"`, with `\"` for a quote inside). Only these fields exist; any other
one stops the build.

```yaml
---
title: "Customize your browser by just asking: Zarp and Claude Code or Codex"
description: "One sentence of 150 to 160 characters, shown under the title in search results and on social networks. It sums the post up and makes people want to read it."
date: 2026-12-02
updated: 2026-12-10
tags: [mcp, customization]
cover: /assets/blog/customize-your-browser-by-asking/cover.png
cover_alt: "Zarp's settings, MCP section, with the Connect to Claude Code button"
draft: false
---
```

| Field | Required | Rule |
|---|---|---|
| `title` | yes | The page's H1 and `<title>` (followed by " — Zarp blog"). 90 characters at most; aim for 60 or fewer. Sentence case. |
| `description` | yes | The meta description: **150 to 160 characters**, counted after unquoting. Plain text. |
| `date` | yes | `YYYY-MM-DD`, the publication date (UTC), the same as in the file name. |
| `updated` | no | `YYYY-MM-DD`, on or after `date`. Set it when you change a published post meaningfully. |
| `tags` | yes | 1 to 5 tags, `[a, b]` or one `- tag` per line. Lower-case letters, digits, single spaces or hyphens. Reuse existing tags before making new ones. |
| `cover` | no | A PNG or JPEG under `/assets/blog/` (see Images). Shown at the top of the post and used as the social image. Without it, the social image is `/assets/zarp-icon-512.png`. |
| `cover_alt` | with `cover` | What the cover shows, for people who can't see it. |
| `draft` | no | `true` keeps the post out of the site, the feed and the sitemap. Default `false`. |
| `translation_fr` | no | Leave it out. Only for a post that has a French version: its root-relative path (`/blog/…/`), which adds the hreflang links. |

**Scheduling:** a post dated after today (UTC) is left out until that day. The website is only
rebuilt by `script/deploy_website`: a scheduled post goes online at the first deployment on or after
its date.

## Body

Markdown, after the front matter. Supported:

- headings `##`, `###`, `####` (they get an id: `## Split view` → `#split-view`);
- paragraphs, `**bold**`, `*italic*`, `` `inline code` ``, links `[text](address)`;
- lists (`-` or `1.`, nested by indenting 2 spaces), blockquotes (`>`), tables (GitHub style,
  with a `| --- |` line under the header), horizontal rules (`---`);
- fenced code blocks (three backticks, with a language if you like: ` ```json `);
- images `![alt text](/assets/blog/…)`. An image alone in its paragraph becomes a figure; a title
  (`![alt](/assets/blog/x.png "Caption")`) becomes its caption.

Rules:

- **No H1 (`#`) in the body**: the title is the page's only H1. No heading deeper than `####`.
  Start with an introduction paragraph, then `##` sections.
- **No HTML**: it is shown as text, not interpreted. Footnotes, task lists, emoji shortcodes and
  reference-style links (`[text][1]`) are not supported either.
- **Internal links** are root-relative paths, never `https://zarp-app.com/…` and never relative
  (`../`): the home page `/` (or `/fr/`, `/es/`), the download section `/#get`, the blog `/blog/`,
  another post `/blog/<slug>/` (with its trailing slash). Each one must lead to a page that exists:
  a link to a draft, a future post or a typo stops the build. Link to the home page where it helps,
  and to related posts.
- **External links**: full `https://` addresses. Link to the source of a fact about another
  product when you can.
- **Facts about Zarp** come from the repository: [`README.md`](../../README.md),
  [`CLAUDE.md`](../../CLAUDE.md) (in French) and the site's own pages. Don't announce what isn't
  built, don't invent numbers (speed, cost savings, users), and keep comparisons with other
  terminals factual, dated and fair. Zarp is early (see the version on the home page) and a fork of
  Warp: say so where it matters, and never present Warp's work as Zarp's.
- Length: 800 to 1,300 words is the usual range. The reading time is computed (220 words a
  minute).

## Images

- Files go in `website/assets/blog/<slug>/` and are written `/assets/blog/<slug>/name.ext` in the post.
- Formats: PNG, JPEG, WebP, GIF, AVIF or SVG in the body; **PNG or JPEG for `cover`** (social
  networks don't all read WebP). Cover: 1200 × 630 pixels.
- Keep them light: under 300 KB each, about 1600 pixels wide at most. Width and height are read
  from the file and written on the page (PNG, JPEG, GIF, WebP).
- Every image needs alt text describing what it shows. A missing file stops the build.

## Check before you commit

```bash
node script/build_blog.mjs --check      # checks every post (drafts too), writes nothing
node --test script/blog/                # the blog builder's tests
```

To see the pages, assemble the site and open it with any static server:

```bash
./script/deploy_website --build-only    # builds target/website, blog included
python3 -m http.server 8080 -d target/website   # then http://localhost:8080/blog/
```

`BLOG_TODAY=2027-01-15 node script/build_blog.mjs target/website` previews a scheduled post.
