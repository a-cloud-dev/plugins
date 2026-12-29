import { mkdir, writeFile } from 'node:fs/promises'
import { createRequire } from 'node:module'

const { chromium } = createRequire(import.meta.url)('playwright')
const [folder, set = 'texts'] = process.argv.slice(2)
const { TEXTS } = await import(`./${set}.mjs`)
await mkdir(folder, { recursive: true })
const browser = await chromium.launch()
for (const dots of [200, 300]) {
  const context = await browser.newContext({ viewport: { width: 794, height: 1123 }, deviceScaleFactor: dots / 96 })
  const page = await context.newPage()
  for (const [name, html] of Object.entries(TEXTS)) {
    await page.setContent(html)
    await page.screenshot({ path: `${folder}/${name}-${dots}.png` })
    await writeFile(`${folder}/${name}.txt`, await page.evaluate(() => document.body.innerText))
  }
}
await browser.close()
