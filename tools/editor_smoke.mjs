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
      window.init = canEdit => window.send({ type: 'acloud:init', name, canEdit, serverTex: name.endsWith('.tex'), exportFormat: name.endsWith('.tex') ? 'overleaf' : 'png', bytes: new TextEncoder().encode(text).buffer })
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
      await frame.getByRole('button', { name: 'Compiler settings' }).click()
      await frame.getByRole('menuitem', { name: 'Server · xelatex' }).click()
      assert.equal(await page.evaluate(() => window.messages.filter(m => m.action === 'tex:compile').length), 0)
      await frame.getByText('Compile PDF', { exact: true }).click()
      await page.waitForFunction(() => window.messages.some(m => m.action === 'tex:compile'))
      const request = await page.evaluate(() => window.messages.find(m => m.action === 'tex:compile'))
      assert.equal(request.payload.engine, 'xelatex')
      assert.equal(request.payload.mainFile, 'main.tex')
      assert.equal(request.payload.files[0].text, text)
      await frame.getByText('Stop waiting', { exact: true }).click()
      await page.evaluate(id => window.send({ type: 'acloud:rpc:result', id, ok: true, result: { ok: true, log: '', pdfBase64: 'JVBERi0=', cached: true, durationMs: 10 } }), request.id)
      await frame.getByText('Compile PDF', { exact: true }).click()
      await page.waitForFunction(() => window.messages.filter(m => m.action === 'tex:compile').length === 2)
      const second = await page.evaluate(() => window.messages.filter(m => m.action === 'tex:compile')[1])
      await page.evaluate(id => window.send({ type: 'acloud:rpc:result', id, ok: true, result: { ok: false, log: 'Server compilation failed', pdfBase64: null, cached: true, durationMs: 10 } }), second.id)
      await frame.getByText('Server · xelatex · Cached', { exact: true }).waitFor()
      await frame.getByRole('button', { name: 'Compiler settings' }).click()
      await frame.getByRole('menuitem', { name: 'Browser · pdfLaTeX' }).click()
      await frame.getByRole('button', { name: 'More actions' }).click()
      await frame.getByRole('menuitem', { name: 'Open in Overleaf' }).click()
      await wait('acloud:overleaf')
      assert.equal(await page.evaluate(() => window.messages.find(m => m.type === 'acloud:overleaf').text), text)
      await page.waitForTimeout(250)
    } else if (id === 'diagrams') {
      await frame.locator('img').waitFor()
      await frame.getByText('Export PNG').click()
      await wait('acloud:export-png')
    } else {
      await frame.getByText('Measuring motion with sound waves').first().waitFor()
    }
    await page.evaluate(() => document.fonts.ready)
    if (process.argv.includes('--screenshots') && id !== 'tex') {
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

  const projectPage = await browser.newPage({ viewport: { width: 1360, height: 820 } })
  projectPage.setDefaultTimeout(16000)
  const projectErrors = []
  projectPage.on('pageerror', err => projectErrors.push(err.message))
  await projectPage.route('**/*', async route => {
    const url = route.request().url()
    if (url === 'https://test.invalid/') return route.fulfill({ contentType: 'text/html', body: '<body></body>' })
    assert.equal(url, 'https://test.invalid/editor')
    await route.fulfill({
      contentType: 'text/html',
      headers: { 'Content-Security-Policy': "sandbox allow-scripts; default-src 'none'; script-src 'unsafe-inline' 'wasm-unsafe-eval' blob:; style-src 'unsafe-inline'; img-src data: blob:; font-src data:; connect-src 'none'" },
      body: await readFile('plugins/tex/assets/editor.html'),
    })
  })
  await projectPage.goto('https://test.invalid/')
  const projectFiles = [
    {
      path: 'main.tex',
      canEdit: true,
      text: String.raw`\documentclass[twocolumn]{article}
\usepackage{amsmath}

\title{Wave Propagation in Layered Media}
\author{Luna Rivera \and Sam Patel}
\date{December 2026}

\begin{document}
\maketitle

\input{sections/abstract}
\input{sections/introduction}
\input{sections/experiments}
\clearpage
\section{Supplementary data}
Measurements were collected at room temperature.

\end{document}
`,
    },
    {
      path: 'sections/abstract.tex',
      canEdit: true,
      text: String.raw`\begin{abstract}
We present a concise analytical model for wave dispersion across coupled acoustic layers and validate it against high-speed track measurements.
\end{abstract}
`,
    },
    {
      path: 'sections/introduction.tex',
      canEdit: true,
      text: String.raw`\section{Introduction}
A wave carries energy through space at phase velocity $v = f\lambda$, where $f$ denotes frequency and $\lambda$ wavelength.

\subsection{Doppler Shift}
For a moving source with speed $v_s$, the observed frequency satisfies:
\[
  f' = f \left(\frac{v}{v - v_s}\right)
\]
`,
    },
    {
      path: 'sections/experiments.tex',
      canEdit: true,
      text: String.raw`\section{Experiments}
We evaluate convergence under step sizes $\eta > 0$:
\begin{align}
  \theta_{k+1} &= \theta_k - \eta \nabla \mathcal{L}(\theta_k) \\
  \|\nabla \mathcal{L}(\theta_k)\|_2 &\le \varepsilon
\end{align}
`,
    },
    {
      path: 'references.bib',
      canEdit: true,
      text: `@article{rivera2026,
  author = {Rivera, Luna and Patel, Sam},
  title = {Wave Propagation in Layered Media},
  journal = {Acoustics Letters},
  year = {2026}
}
`,
    },
  ]
  await projectPage.evaluate(files => {
    window.rpcs = []
    const frame = document.createElement('iframe')
    frame.sandbox = 'allow-scripts'
    frame.style = 'position:fixed;inset:0;width:100%;height:100%;border:0'
    window.addEventListener('message', ({ data }) => {
      if (data.type === 'acloud:ready') {
        frame.contentWindow.postMessage({
          type: 'acloud:init',
          name: 'main.tex',
          canEdit: true,
          exportFormat: 'overleaf',
          project: { name: 'Wave Propagation', active: 'main.tex', files },
          bytes: new TextEncoder().encode(files[0].text).buffer,
        }, '*')
      } else if (data.type === 'acloud:rpc') {
        window.rpcs.push({ action: data.action, payload: data.payload })
        if (data.action === 'tex:add') {
          frame.contentWindow.postMessage({
            type: 'acloud:rpc:result',
            id: data.id,
            ok: true,
            result: { path: data.payload.path, text: '', canEdit: true },
          }, '*')
        } else if (data.action === 'tex:save') {
          frame.contentWindow.postMessage({
            type: 'acloud:rpc:result',
            id: data.id,
            ok: true,
            result: { path: data.payload.path },
          }, '*')
        }
      }
    })
    frame.src = '/editor'
    document.body.append(frame)
  }, projectFiles)

  const pFrame = projectPage.frameLocator('iframe')
  await pFrame.getByText('Wave Propagation').first().waitFor()
  await pFrame.locator('canvas').first().waitFor({ timeout: 24000 })
  await projectPage.evaluate(() => document.fonts.ready)
  await projectPage.waitForTimeout(300)
  assert.deepEqual(await pFrame.locator('.outline-section .outline-title').allTextContents(), ['Introduction', 'Doppler Shift', 'Experiments', 'Supplementary data'])
  const width = await pFrame.locator('.source-pane').evaluate(node => node.clientWidth)
  const previewWidth = await pFrame.locator('.preview-pane').evaluate(node => node.clientWidth)
  assert.ok(Math.abs(width - previewWidth) <= 1)
  await pFrame.getByRole('button', { name: 'introduction.tex', exact: true }).click()
  const pSource = pFrame.locator('textarea').first()
  assert.match(await pSource.inputValue(), /Doppler Shift/)
  await pSource.press('Control+Home')
  await pSource.press('ArrowRight')
  const caret = await pSource.evaluate(node => node.selectionStart)
  await pFrame.getByRole('button', { name: 'Switch to main.tex' }).click()
  await pFrame.getByRole('button', { name: 'Switch to sections/introduction.tex' }).click()
  await projectPage.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))))
  assert.equal(await pSource.evaluate(node => node.selectionStart), caret)
  await projectPage.mouse.move(0, 0)
  if (process.argv.includes('--screenshots')) {
    await mkdir('plugins/tex/docs', { recursive: true })
    await projectPage.screenshot({ path: 'plugins/tex/docs/editor.png' })
  }
  for (let i = 0; i < 4; i++) await pFrame.getByRole('button', { name: 'Zoom out' }).click()
  await pFrame.getByRole('button', { name: 'Next page' }).click()
  await pFrame.locator('.page-counter').getByText('2 / 2').waitFor()
  await pFrame.getByRole('button', { name: 'Previous page' }).click()
  await pFrame.locator('.page-counter').getByText('1 / 2').waitFor()
  await pFrame.getByRole('button', { name: 'Fit width' }).click()
  await pFrame.getByRole('button', { name: 'PDF', exact: true }).click()
  await pFrame.getByRole('button', { name: 'Split', exact: true }).click()
  await pFrame.getByRole('button', { name: 'Switch to main.tex' }).waitFor()
  await pFrame.getByRole('button', { name: 'Close tab sections/introduction.tex' }).click()
  assert.match(await pSource.inputValue(), /documentclass/)
  await pFrame.getByRole('button', { name: 'Search project' }).click()
  await pFrame.getByRole('searchbox', { name: 'Search project' }).fill('Doppler Shift')
  await pFrame.getByRole('button', { name: /introduction.tex.*Doppler Shift/ }).click()
  await projectPage.waitForFunction(() => window.rpcs.filter(r => r.action === 'tex:presence').length > 0)
  await projectPage.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(() => requestAnimationFrame(resolve)))))
  assert.equal(await pSource.evaluate(node => node.value.slice(node.selectionStart, node.selectionEnd)), 'Doppler Shift')
  await pFrame.getByRole('button', { name: 'Files & Outline' }).click()
  await projectPage.setViewportSize({ width: 390, height: 844 })
  assert.ok(await pFrame.locator('.activity-rail').evaluate(node => node.clientHeight < 60))
  await pFrame.getByRole('button', { name: 'Code', exact: true }).click()
  await pFrame.getByRole('button', { name: 'Toggle sidebar' }).click()
  assert.ok(await pFrame.locator('.source-pane').evaluate(node => node.clientHeight > 420))
  assert.ok(await pSource.evaluate(node => node.scrollWidth <= node.clientWidth + 1))
  assert.ok(await pFrame.locator('.tex-app').evaluate(node => node.scrollWidth <= node.clientWidth))
  if (process.argv.includes('--screenshots')) await projectPage.screenshot({ path: 'plugins/tex/docs/mobile.png' })
  await projectPage.setViewportSize({ width: 1360, height: 820 })
  await pFrame.getByRole('button', { name: 'Toggle sidebar' }).click()
  await pFrame.getByRole('button', { name: 'New file' }).click()
  await pFrame.getByLabel('File path').fill('sections/conclusion.tex')
  await pFrame.getByRole('button', { name: 'Create file' }).click()
  await pFrame.getByRole('button', { name: 'conclusion.tex', exact: true }).waitFor()
  await pSource.fill('\\section{Conclusion}\nAll tests passed.\n')
  await pSource.press('Control+s')
  await projectPage.waitForFunction(() => window.rpcs.some(r => r.action === 'tex:save' && r.payload.path === 'sections/conclusion.tex'))
  await pFrame.getByRole('button', { name: 'Find and replace (Ctrl+F)' }).click()
  await pFrame.getByLabel('Find in file').fill('Conclusion')
  await pFrame.getByRole('search').getByText('1 / 1').waitFor()
  assert.deepEqual(projectErrors, [])
  console.log('tex-project passed')
  await projectPage.close()
} finally {
  await browser.close()
}
