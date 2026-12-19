import { chromium } from 'playwright'
import assert from 'node:assert/strict'
import { readFile, mkdir } from 'node:fs/promises'

const wiki = {
  spaces: [{ id: 1, data: { name: 'Research handbook', key: 'RES', description: 'Team documentation' } }],
  pages: [
    { id: 10, updatedAt: 1766000000, data: { spaceId: 1, parentId: null, title: 'Field research guide', starred: true, labels: ['Research', 'Handbook'], body: '# Field research guide\n\nA practical guide to planning and conducting field studies. Use this handbook to prepare consistent sessions and share findings with the team.\n\n## Before the session\n\nDefine the research question and agree on the evidence needed to answer it.\n\n- Review existing findings and identify gaps\n- Recruit participants across relevant groups\n- Prepare a discussion guide and consent form\n\n## During the session\n\nCapture observations in context. Record what participants do and say, then summarize emerging themes after each session.' } },
    { id: 11, data: { spaceId: 1, parentId: 10, title: 'Recruitment checklist', body: '# Recruitment checklist' } },
    { id: 12, data: { spaceId: 1, parentId: 10, title: 'Interview templates', body: '# Interview templates' } },
    { id: 13, data: { spaceId: 1, parentId: null, title: 'Synthesis and reporting', body: '# Synthesis and reporting' } },
    { id: 14, data: { spaceId: 1, parentId: null, title: 'Research ethics', body: '# Research ethics' } },
  ],
  comments: [], templates: [], files: [],
}

const issueRows = [
  ['Map participant onboarding flow', 'backlog', 'medium', 'Maya Chen'],
  ['Define study consent checklist', 'backlog', 'high', 'Jordan Lee'],
  ['Build session notes workspace', 'in_progress', 'high', 'Alex Rivera'],
  ['Improve research export', 'in_progress', 'medium', 'Maya Chen'],
  ['Review interview templates', 'review', 'medium', 'Jordan Lee'],
  ['Publish field research guide', 'done', 'low', 'Alex Rivera'],
  ['Set up study repository', 'done', 'medium', 'Maya Chen'],
]
const projects = {
  projects: [{ id: 1, data: { name: 'Research workspace', key: 'RES', description: 'Planning and delivery for the research team.' } }],
  issues: issueRows.map(([title, status, priority, assignee], i) => ({
    id: i + 1, data: { projectId: 1, code: 'RES-' + (i + 1), title, status, priority, assignee, sprint: 'Sprint 04', description: 'Prepare and review the deliverable with the research team.' },
  })),
  releases: [], comments: [], activity: [], users: [], files: [],
}

const markdown = `# Field research guide

A practical guide to planning and conducting field studies. Use this handbook to prepare consistent sessions and share findings.

## Before the session

Define the research question and agree on the evidence needed to answer it.

- Review existing findings and identify gaps
- Recruit participants across relevant groups
- Prepare a discussion guide and consent form

## During the session

Capture observations in context. Record what participants do and say.

## After the session

Summarize emerging themes and share the notes with the team.
`

const fixtures = [
  { id: 'wiki', html: 'index.html', bootstrap: wiki },
  { id: 'projects', html: 'index.html', bootstrap: projects },
  { id: 'markdown-pro', html: 'editor.html', text: markdown },
]

const browser = await chromium.launch()
try {
  for (const fixture of fixtures) {
    for (const viewport of [{ width: 1280, height: 760 }, { width: 390, height: 760 }]) {
      const page = await browser.newPage({ viewport })
      page.setDefaultTimeout(7000)
      const errors = []
      page.on('pageerror', err => errors.push(err.message))
      const html = await readFile('plugins/' + fixture.id + '/assets/' + fixture.html)
      await page.route('**/*', async route => {
        const url = route.request().url()
        if (url === 'https://test.invalid/') return route.fulfill({ contentType: 'text/html', body: '<!doctype html><body></body>' })
        assert.equal(url, 'https://test.invalid/editor')
        return route.fulfill({
          contentType: 'text/html',
          headers: { 'Content-Security-Policy': "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; connect-src 'none'" },
          body: html,
        })
      })
      await page.goto('https://test.invalid/')
      await page.evaluate(({ bootstrap, text }) => {
        window.messages = []
        const frame = document.createElement('iframe')
        frame.sandbox = 'allow-scripts'
        frame.style = 'position:fixed;inset:0;width:100%;height:100%;border:0'
        window.send = data => frame.contentWindow.postMessage(data, '*')
        window.addEventListener('message', ({ data }) => {
          window.messages.push(data)
          if (data.type === 'acloud:ready' && text) window.send({ type: 'acloud:init', name: 'guide.md', mime: 'text/markdown', canEdit: true, text })
          if (data.type === 'acloud:rpc') {
            const result = data.action === 'bootstrap' ? bootstrap : data.action === 'prefs.get' ? { prefs: {} } : {}
            window.send({ type: 'acloud:rpc:result', id: data.id, ok: true, result })
          }
        })
        frame.src = '/editor'
        document.body.append(frame)
      }, fixture)
      const frame = page.frameLocator('iframe')
      if (fixture.id === 'wiki') {
        await frame.getByRole('heading', { name: 'Field research guide' }).waitFor()
      } else if (fixture.id === 'projects') {
        await frame.getByText('Map participant onboarding flow').waitFor()
      } else {
        await frame.locator('textarea').first().waitFor()
        if (viewport.width < 680) await frame.getByTitle('Preview').click()
      }
      await page.evaluate(() => document.fonts.ready)
      if (viewport.width === 1280) {
        const dir = 'plugins/' + fixture.id + '/docs'
        await mkdir(dir, { recursive: true })
        await page.screenshot({ path: dir + '/workspace.png' })
      }
      if (fixture.id === 'wiki') {
        if (viewport.width < 760) await frame.getByTitle('Toggle page tree').click()
        await frame.getByRole('button', { name: 'Recruitment checklist' }).click()
        await frame.getByRole('heading', { name: 'Recruitment checklist' }).waitFor()
        await frame.getByLabel("Edit", { exact: true }).click()
        await frame.locator('textarea').fill('Edited checklist')
        if (viewport.width < 760) await frame.getByTitle('Toggle page tree').click()
        await frame.locator('.wiki-page-link').filter({ hasText: 'Field research guide' }).click()
        await frame.getByText('Unsaved changes').waitFor()
        await frame.getByRole('button', { name: 'Stay here' }).click()
        assert.equal(await frame.locator('textarea').inputValue(), 'Edited checklist')
      } else if (fixture.id === 'projects') {
        await frame.getByText('Map participant onboarding flow').click()
        await frame.getByText('RES-1 — Details').waitFor()
        await frame.getByRole('button', { name: 'Cancel' }).click()
        await frame.getByLabel("List", { exact: true }).click()
        await frame.getByRole('columnheader', { name: 'Title' }).waitFor()
      } else {
        if (viewport.width < 680) await frame.getByTitle('Write', { exact: true }).click()
        const source = frame.locator('textarea').first()
        await source.fill(markdown + '\nUpdated notes.')
        await source.press('Control+s')
        await page.waitForFunction(() => window.messages.some(m => m.type === 'acloud:save'))
        assert.equal(await page.evaluate(() => window.messages.find(m => m.type === 'acloud:save').text), markdown + '\nUpdated notes.')
      }
      assert.deepEqual(errors, [])
      console.log(fixture.id, viewport.width, 'passed')
      await page.close()
    }
  }
} finally {
  await browser.close()
}
