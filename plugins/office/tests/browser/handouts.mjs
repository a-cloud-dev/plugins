import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

test('handouts and notes pages go to the device as a PDF of their own', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  await at.frame.getByRole('button', { name: 'Datei', exact: true }).click()
  await at.frame.getByRole('button', { name: 'Exportieren' }).click()
  await at.frame.getByRole('radio', { name: 'Dieses Gerät' }).check()
  const given = async (count) => {
    await at.frame.locator('body').evaluate((_, count) => new Promise((ready) => setInterval(() => window.given.length === count && ready(), 50)), count)
    const { name, bytes } = (await at.frame.locator('body').evaluate(() => window.given)).at(-1)
    return { name, pages: (Buffer.from(bytes).toString('latin1').match(/\/Type\s*\/Page\b/g) ?? []).length }
  }
  await at.frame.getByRole('button', { name: /Handzettel/ }).click()
  assert.deepEqual(await given(1), { name: 'pitch-de – Handzettel.pdf', pages: 2 })
  await at.frame.getByRole('combobox', { name: 'Folien je Seite' }).selectOption('6')
  await at.frame.getByRole('button', { name: /Handzettel/ }).click()
  assert.deepEqual(await given(2), { name: 'pitch-de – Handzettel.pdf', pages: 1 })
  await at.frame.getByRole('button', { name: /Notizenseiten/ }).click()
  assert.deepEqual(await given(3), { name: 'pitch-de – Notizen.pdf', pages: 6 })
  await at.page.close()
})
