import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

test('a cell with an error says which cell is to blame and leads there', async () => {
  const at = await opened('blank-de.xlsx', '.cells canvas')
  const box = at.frame.getByRole('combobox', { name: 'Namenfeld' })
  const go = async (name) => {
    await box.fill(name)
    await at.page.keyboard.press('Enter')
  }
  for (const [cell, text] of [['A1', '5'], ['A2', '12 Stück'], ['B2', '=A1*A2'], ['D4', '=B2+1']]) {
    await go(cell)
    await at.page.keyboard.type(text)
    await at.page.keyboard.press('Enter')
  }
  await go('D4')
  const card = at.frame.locator('.error-card')
  await card.getByText('Der Fehler beginnt in B2.').waitFor()
  await card.getByText('In A2 steht „12 Stück“. Das ist Text, keine Zahl.').waitFor()
  await card.getByRole('button', { name: 'Zu B2 gehen' }).click()
  await card.getByRole('button', { name: 'Zu A2 gehen' }).click()
  await card.waitFor({ state: 'detached' })
  assert.equal(await box.inputValue(), 'A2')
  await at.page.keyboard.type('12')
  await at.page.keyboard.press('Enter')
  await go('D4')
  await at.page.waitForTimeout(600)
  assert.equal(await card.count(), 0)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
