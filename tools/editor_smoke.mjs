import { chromium } from 'playwright'
import assert from 'node:assert/strict'
import { readFile, mkdir } from 'node:fs/promises'

const fixtures = {
  tex: ['paper.tex', String.raw`\documentclass{article}
\usepackage{amsmath}

\begin{document}
\section{Light and motion}

A wave carries energy through space. Its speed is
determined by the frequency $f$ and wavelength $\lambda$.

\[
  v = f \lambda
\]

\subsection{The Doppler effect}

For a moving source, the observed frequency changes
as the distance between source and observer changes.

\[
  f' = f \left(\frac{v}{v-v_s}\right)
\]

\section{Observations}
We measure the frequency at three positions along
a straight track and compare the results.
\end{document}`],
  references: ['library.bib', `@article{rivera2026,
  author = {Rivera, Luna and Patel, Sam},
  title = {Measuring motion with sound waves},
  journal = {Acoustics Lab Notes},
  year = {2026},
  volume = {12}
}
@book{zhang2025, title={A field guide to acoustics}, author={Zhang, Lin}, year={2025}}
@article{shah2024, title={Waveforms in open spaces}, author={Shah, Ari}, year={2024}}
@book{lee2023, title={Principles of signal processing}, author={Lee, Alex}, year={2023}}`],
  diagrams: ['workflow.gv', `digraph Workflow {
  graph [bgcolor="transparent", nodesep=0.5, ranksep=0.6];
  node [shape=box, style="rounded,filled", fontname="Helvetica",
        color="#9aaed1", fillcolor="#e9f1ff", margin=0.18];
  edge [color="#728199", fontname="Helvetica"];

  input [label="Record signal"];
  clean [label="Filter noise"];
  test [label="Clear signal?", shape=diamond,
        fillcolor="#fff3cf", color="#dfb657"];
  analyse [label="Measure frequency"];
  plot [label="Plot results", fillcolor="#ceefdf"];
  retry [label="Adjust sensor", fillcolor="#ffe2db"];

  input -> clean -> test;
  test -> analyse [label=" Yes"];
  test -> retry [label=" No"];
  retry -> input;
  analyse -> plot;
}`],
}

const browser = await chromium.launch()
try {
  for (const [id, [name, text]] of Object.entries(fixtures)) {
    const page = await browser.newPage({ viewport: { width: 1280, height: 760 } })
    page.setDefaultTimeout(12000)
    page.on('console', msg => { if (msg.type() === 'error') console.error(msg.text().slice(0,200)) })
    const errors = []
    page.on('pageerror', err => errors.push(err.message))
    await page.route('**/*', async route => {
      const url = route.request().url()
      if (url === 'https://test.invalid/') return route.fulfill({ contentType: 'text/html', body: '<body></body>' })
      assert.equal(url, 'https://test.invalid/editor')
      await route.fulfill({
        contentType: 'text/html',
        headers: { 'Content-Security-Policy': "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; connect-src 'none'" },
        body: await readFile('plugins/' + id + '/assets/editor.html'),
      })
    })
    await page.goto('https://test.invalid/')
    await page.evaluate(({ name, text }) => {
      window.messages = []
      const frame = document.createElement('iframe')
      frame.sandbox = 'allow-scripts'
      frame.style = 'position:fixed;inset:0;width:100%;height:100%;border:0'
      window.send = data => frame.contentWindow.postMessage(data, '*')
      window.init = canEdit => window.send({ type: 'acloud:init', name, canEdit, exportFormat: name.endsWith('.tex') ? 'overleaf' : 'png', bytes: new TextEncoder().encode(text).buffer })
      window.addEventListener('message', ({ data }) => {
        window.messages.push(data)
        if (data.type === 'acloud:ready') window.init(true)
      })
      frame.src = '/editor'
      document.body.append(frame)
    }, { name, text })
    const frame = page.frameLocator('iframe')
    const wait = type => page.waitForFunction(t => window.messages.some(m => m.type === t), type)
    await wait('acloud:ready')
    if (id === 'tex') {
      await frame.locator('.katex').first().waitFor()
      await frame.getByText('Compile PDF', { exact: true }).click()
      await frame.locator('canvas').waitFor({ timeout: 24000 }).catch(async error => {
        console.error((await frame.locator('body').innerText()).slice(-1800))
        throw error
      })
      await frame.getByRole('button', { name: 'Export compiled PDF' }).click()
      await wait('acloud:export-pdf')
      assert.equal(await page.evaluate(() => new TextDecoder().decode(window.messages.find(m => m.type === 'acloud:export-pdf').bytes.slice(0, 5))), '%PDF-')
      await frame.getByText('Overleaf', { exact: true }).click()
      await wait('acloud:overleaf')
      assert.equal(await page.evaluate(() => window.messages.find(m => m.type === 'acloud:overleaf').text), text)
    } else if (id === 'diagrams') {
      await frame.locator('img').waitFor()
      await frame.getByText('Export PNG').click()
      await wait('acloud:export-png')
    } else {
      await frame.getByText('Measuring motion with sound waves').first().waitFor()
    }
    await page.evaluate(() => document.fonts.ready)
    if (process.argv.includes('--screenshots')) {
      await mkdir('plugins/' + id + '/docs', { recursive: true })
      await page.screenshot({ path: 'plugins/' + id + '/docs/editor.png' })
    }
    if (id === 'references') await frame.getByText('Source', { exact: true }).click()
    const source = frame.locator('textarea').first()
    assert.equal(await source.inputValue(), text)
    await source.fill(text + '\n')
    await wait('acloud:dirty')
    await source.press('Control+s')
    await wait('acloud:save')
    assert.equal(await page.evaluate(() => window.messages.find(m => m.type === 'acloud:save').text), text + '\n')
    await page.evaluate(() => window.send({ type: 'acloud:save-failed' }))
    await page.waitForFunction(() => window.messages.filter(m => m.type === 'acloud:dirty' && m.dirty).length >= 2)
    await source.press('Control+s')
    await page.waitForFunction(() => window.messages.filter(m => m.type === 'acloud:save').length === 2)
    await source.fill(text + '\n\n')
    await page.evaluate(() => window.send({ type: 'acloud:saved', revision: '2' }))
    await page.waitForFunction(() => window.messages.filter(m => m.type === 'acloud:dirty' && m.dirty).length >= 4)
    await page.evaluate(() => window.init(false))
    await frame.locator('textarea[readonly]').first().waitFor()
    await page.evaluate(() => window.send({ type: 'acloud:request-save' }))
    await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
    assert.equal(await page.evaluate(() => window.messages.filter(m => m.type === 'acloud:save').length), 2)
    assert.deepEqual(errors, [])
    console.log(id, 'passed')
    await page.close()
  }
} finally {
  await browser.close()
}
