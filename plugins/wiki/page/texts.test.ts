import { expect, test } from 'vitest'
import { de } from './texts/de.ts'
import { en } from './texts/en.ts'

declare global {
  interface ImportMeta {
    glob: (patterns: string[], options: object) => Record<string, string>
  }
}

const FAMILIES: Record<string, string[]> = {
  'access.': ['none', 'view', 'comment', 'edit'],
  'blog.': ['move.title', 'copy.title'],
  'copy.': ['start', 'find', 'with'],
  'home.': ['drafts', 'starred', 'visited'],
  'home.all.': ['drafts', 'starred', 'visited'],
  'mine.': ['visited', 'created', 'drafts', 'starred', 'visited.empty', 'created.empty', 'drafts.empty', 'starred.empty'],
  'cover.': ['none', 'space', 'sky', 'mint', 'sand', 'rose', 'plum', 'night', 'forest', 'stone'],
  'edit.': ['saved', 'saving', 'unsaved', 'failed', 'fresh'],
  'export.': ['word', 'html', 'markdown', 'word.good', 'html.good', 'markdown.good'],
  'page.': ['move', 'copy'],
  'page.is.': ['trashed', 'archived'],
  'page.watch.': ['on', 'off'],
  'history.look.': ['gained', 'lost', 'other'],
  'history.what.': ['bold', 'italic', 'underline', 'strike', 'superscript', 'subscript', 'link', 'image', 'heading', 'list', 'box'],
  'settings.part.': ['details', 'access', 'shortcuts', 'templates', 'archive'],
  'several.': ['label', 'unlabel', 'move.done', 'label.done', 'unlabel.done', 'archived.done', 'trashed.done'],
  'several.sort.': ['title', 'new', 'old'],
  'files.kind.': ['document', 'picture', 'media'],
  'files.sort.': ['size', 'name'],
  'follow.': ['on', 'off'],
  'feed.': ['news', 'following', 'popular'],
  'feed.empty.': ['news', 'following', 'popular'],
  'block.': ['late', 'posts', 'children', 'tasks', 'mine', 'recent', 'label', 'include', 'excerpt'],
  'problem.': ['unreadable', 'unknown', 'too_many', 'too_large', 'rights', 'empty', 'broken', 'too_long', 'left_out', 'person', 'remark', 'remarks', 'remarks_cut', 'embedded', 'file', 'cut', 'split', 'versions', 'locked', 'locked_edit'],
  'plan.': ['tomorrow', 'monday'],
  'restrict.': ['view', 'edit'],
  'restrict.limit.': ['none', 'edit', 'view'],
  'restrict.inherited.': ['view', 'edit'],
  'tasks.due.': ['late', 'today', 'week', 'none'],
  'status.': ['draft', 'progress', 'review', 'done'],
  'status.colour.': ['gray', 'blue', 'green', 'amber', 'red', 'violet'],
  'role.': ['view', 'comment', 'edit', 'admin'],
  'template.group.': ['meetings', 'planning', 'decisions', 'guides', 'own', 'all'],
  'transfer.kind.': ['import', 'export'],
  'transfer.state.': ['reading', 'scanning', 'making', 'filling', 'talking', 'gathering', 'packing', 'joining'],
  'transfer.status.': ['running', 'done', 'failed'],
  'starter.': ['blank', 'knowledge', 'personal', 'project', 'team'],
}

const WORDS = new Set(['datetime', 'trashed', 'none', 'page', 'on', 'off'])

const sources = import.meta.glob(['./**/*.{ts,tsx}', '!./texts/**', '!./**/*.test.ts'], { query: '?raw', import: 'default', eager: true })
const source = Object.values(sources).join('\n')

const calls = [...source.matchAll(/\b(?:t|fill)\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g)].map((found) => found[1] ?? '')
const plain = calls.flatMap((call) => [...call.matchAll(/'([\w.]+)'/g)].map((found) => found[1] ?? ''))
const counted = [...source.matchAll(/\bmany\('([\w.]+)'/g)].flatMap((found) => [found[1] ?? '', `${found[1]}.one`])
const composed = Object.entries(FAMILIES).flatMap(([start, ends]) => ends.map((end) => start + end))

test('both languages have the same texts', () => {
  expect(Object.keys(de).sort()).toEqual(Object.keys(en).sort())
})

test.each([
  ['English', en],
  ['German', de],
])('%s has every key the page asks for', (_, texts) => {
  const missing = [...plain, ...counted, ...composed].filter((key) => !(key in texts) && !WORDS.has(key))
  expect(missing).toEqual([])
})

test('every composed key belongs to a known family', () => {
  const starts = [...source.matchAll(/`([a-z][\w.]*\.)\$\{/g)].map((found) => found[1] ?? '')
  expect([...new Set(starts)].filter((start) => !(start in FAMILIES))).toEqual([])
})
