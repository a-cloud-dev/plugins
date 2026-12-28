import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const INSERT = {
  chart: async (at) => {
    await at.press('Diagramm')
    await at.frame.locator('.look').first().click()
  },
  diagram: async (at) => {
    await at.press('Diagrammgrafik')
    await at.frame.locator('.look').first().click()
  },
  table: async (at) => {
    await at.press('Tabelle')
    await at.frame.locator('.table-grid [data-size="3 3"]').click()
  },
}
const TABS = { chart: ['Diagrammentwurf'], diagram: ['Diagrammgrafik'], table: ['Tabellenentwurf', 'Tabellenlayout'] }

for (const [kind, insert] of Object.entries(INSERT)) {
  test(`a ${kind} on a slide offers only what its file keeps`, async () => {
    const at = await opened('blank-de.pptx', '.overlay')
    await at.tab('Einfügen')
    await insert(at)
    await at.frame.locator('.framed .handle').first().waitFor()
    const own = at.frame.locator('.ribbon .context')
    await own.first().waitFor()
    assert.deepEqual(await own.allTextContents(), TABS[kind])
    assert.equal(await at.frame.locator('.framed .turn').count(), 0)
    await at.tab(TABS[kind].at(-1))
    assert.equal(await at.frame.locator('.panel').getByRole('button', { name: 'Drehen' }).count(), 0)

    await at.press('Alternativtext')
    const field = at.frame.locator('.pane textarea').first()
    await field.fill('Umsatz je Quartal')
    await field.blur()
    assert.match(part(await savedFrom(at), 'ppt/slides/slide1.xml'), /descr="Umsatz je Quartal"/)
    assert.deepEqual(at.refused, [])
    await at.page.close()
  })
}
