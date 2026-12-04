// Blog de zarp-app.com : contrôles du générateur (node --test script/blog/).
import assert from 'node:assert/strict'
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'
import { buildBlog, slugFromFilename } from './blog.mjs'

function site(posts) {
  const dir = mkdtempSync(join(tmpdir(), 'zarp-blog-'))
  mkdirSync(join(dir, 'blog', 'posts'), { recursive: true })
  for (const [name, content] of Object.entries(posts)) writeFileSync(join(dir, 'blog', 'posts', name), content)
  return dir
}

const post = (date, body = 'Intro.\n\n## Section\n\nSee the [download section](/#get).') => `---
title: "Run Claude Code in parallel"
description: "Run Claude Code on several tasks at once without agents stepping on each other: one git worktree per task, and a terminal that shows which session needs you."
date: ${date}
tags: [claude code]
---

${body}
`

test('file name gives the date and the slug', () => {
  assert.deepEqual(slugFromFilename('2026-12-04-run-claude-code.md'), { date: '2026-12-04', slug: 'run-claude-code' })
  assert.equal(slugFromFilename('run-claude-code.md'), null)
})

test('no post: an index, a feed and a sitemap with the home pages', () => {
  const out = mkdtempSync(join(tmpdir(), 'zarp-out-'))
  const result = buildBlog({ siteDir: site({}), outDir: out, today: '2026-12-04' })
  assert.deepEqual(result.published, [])
  assert.match(readFileSync(join(out, 'blog', 'index.html'), 'utf8'), /No articles yet/)
  const sitemap = readFileSync(join(out, 'sitemap.xml'), 'utf8')
  for (const loc of ['https://zarp-app.com/', 'https://zarp-app.com/fr/', 'https://zarp-app.com/es/', 'https://zarp-app.com/blog/']) {
    assert.ok(sitemap.includes(`<loc>${loc}</loc>`), loc)
  }
})

test('a published post gets its page under /blog/<slug>/; a future one waits', () => {
  const dir = site({
    '2026-12-04-run-claude-code-in-parallel.md': post('2026-12-04'),
    '2026-12-20-later-post.md': post('2026-12-20')
  })
  const out = mkdtempSync(join(tmpdir(), 'zarp-out-'))
  const result = buildBlog({ siteDir: dir, outDir: out, today: '2026-12-04' })
  assert.deepEqual(result.published, ['run-claude-code-in-parallel'])
  assert.equal(result.skipped[0]?.slug, 'later-post')
  const page = readFileSync(join(out, 'blog', 'run-claude-code-in-parallel', 'index.html'), 'utf8')
  assert.match(page, /<link rel="canonical" href="https:\/\/zarp-app.com\/blog\/run-claude-code-in-parallel\/">/)
  assert.match(page, /Zarp blog/)
})

test('a link to a page that does not exist stops the build', () => {
  const dir = site({ '2026-12-04-broken-link.md': post('2026-12-04', 'Intro.\n\nSee [this](/nowhere/).') })
  assert.throws(() => buildBlog({ siteDir: dir, today: '2026-12-04', write: false }), /no such page/)
})
