import { chromium } from 'playwright'
import assert from 'node:assert/strict'
import { readFile, mkdir } from 'node:fs/promises'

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
      await frame.locator('textarea').first().waitFor()
      if (viewport.width < 680) await frame.getByTitle('Preview').click()
      await page.evaluate(() => document.fonts.ready)
      if (viewport.width === 1280) {
        const dir = 'plugins/' + fixture.id + '/docs'
        await mkdir(dir, { recursive: true })
        await page.screenshot({ path: dir + '/workspace.png' })
      }
      if (viewport.width < 680) await frame.getByTitle('Write', { exact: true }).click()
      const source = frame.locator('textarea').first()
      await source.fill(markdown + '\nUpdated notes.')
      await source.press('Control+s')
      await page.waitForFunction(() => window.messages.some(m => m.type === 'acloud:save'))
      assert.equal(await page.evaluate(() => window.messages.find(m => m.type === 'acloud:save').text), markdown + '\nUpdated notes.')
      assert.deepEqual(errors, [])
      console.log(fixture.id, viewport.width, 'passed')
      await page.close()
    }
  }
} finally {
  await browser.close()
}
