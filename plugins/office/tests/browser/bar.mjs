import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

const until = (at, holds) => at.frame.locator('body').evaluate((_, holds) => new Promise((ready) => setInterval(() => new Function('heard', `return ${holds}`)(window.heard) && ready(), 20)), holds)
const tell = (at, type, data) => at.frame.locator('body').evaluate((_, [type, data]) => window.tell(type, data), [type, data])
const heard = (at, type) => at.frame.locator('body').evaluate((_, type) => window.heard[type], type)

for (const [file, drawn, bold] of [['report-de.docx', '.sheet', 'Fett'], ['budget-de.xlsx', '.cells canvas', 'Fett'], ['pitch-de.pptx', '.stage', 'Fett']]) {
  test(`the bar above ${file} hears its state and commands, and there is no other bar`, async () => {
    const at = await opened(file, drawn)
    await until(at, 'heard.bar?.state === "saved" && heard.commands?.all.length > 40')
    const { all, off } = await heard(at, 'commands')
    assert.ok(all.length <= 300, `${all.length} commands`)
    assert.ok(all.some(({ label }) => label === bold))
    assert.equal(new Set(all.map(({ id }) => id)).size, all.length)
    assert.ok(off.every((id) => all.some((command) => command.id === id)))
    assert.equal(await at.frame.locator('header.title, .search').count(), 0)
    await at.page.close()
  })
}

test('undo, a command and a search from the bar reach the document', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.page.keyboard.type('Hafen am Morgen')
  await until(at, 'heard.bar?.undo && heard.commands')
  await tell(at, 'find', 'Morgen')
  await at.frame.locator('.pane output', { hasText: '1 gefunden' }).waitFor()
  await tell(at, 'find', 'Hafen am')
  await at.frame.locator('.pane input[type=search]').and(at.frame.locator('[value="Hafen am"]')).waitFor()
  await at.frame.locator('.pane output', { hasText: '1 gefunden' }).waitFor()
  await tell(at, 'run', 'comments')
  await until(at, 'heard.bar.comments')
  const { all } = await heard(at, 'commands')
  await tell(at, 'run', all.find(({ label }) => label === 'Wörter zählen').id)
  await at.frame.locator('.dialog').waitFor()
  await at.page.keyboard.press('Escape')
  await tell(at, 'run', 'undo')
  await until(at, 'heard.bar.redo')
  await at.page.close()
})

test('a file changed elsewhere is read again only when nothing would be lost', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await until(at, 'heard.bar?.state === "saved"')
  await at.page.keyboard.type('Hafen')
  await until(at, 'heard.bar.state === "changed"')
  await tell(at, 'changed')
  assert.equal(await heard(at, 'reload'), undefined)
  await until(at, 'heard.bar.state === "saved"')
  await tell(at, 'changed')
  await until(at, 'heard.reload')
  await at.page.close()
})

test('Alt+Q finds a command without the mouse', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  const { keyboard } = at.page
  await keyboard.press('Alt+q')
  await keyboard.type('kursiv')
  await at.frame.getByRole('option', { name: /^Kursiv/ }).first().waitFor()
  await keyboard.press('Enter')
  await at.frame.locator('.ribbon').getByRole('button', { name: 'Kursiv', exact: true }).and(at.frame.locator('[aria-pressed=true]')).waitFor()
  assert.equal(await at.frame.locator('.search').count(), 0)
  await at.page.close()
})

const cutOff = async (at) => {
  await until(at, 'heard.bar?.state === "saved"')
  await at.page.route('**/room/**', () => {})
  await at.page.keyboard.type('Hafen')
  await until(at, 'heard.bar.unsaved')
}

for (const [answer, left] of [['Abbrechen', undefined], ['Verlassen', true]]) {
  test(`only this question keeps unsent words when the arrow leads home, because the cloud asks nobody here: it comes within moments and ${answer} is obeyed`, async () => {
    const at = await opened('blank-de.docx', '.sheet', 'Ada')
    await cutOff(at)
    await tell(at, 'home')
    const dialog = at.frame.getByRole('dialog', { name: 'Ohne Speichern verlassen?' })
    await dialog.waitFor({ timeout: 4000 })
    assert.equal(await heard(at, 'home'), undefined)
    await dialog.getByRole('button', { name: answer }).click()
    await at.gone()
    assert.equal(await heard(at, 'home'), left)
    await at.page.close()
  })
}

test('the way back does not ask when everything is saved', async () => {
  const at = await opened('blank-de.docx', '.sheet', 'Ada')
  await at.page.keyboard.type('Hafen')
  await until(at, 'heard.bar?.unsaved')
  await tell(at, 'home')
  await until(at, 'heard.home')
  assert.equal(await at.frame.locator('.dialog').count(), 0)
  await at.page.close()
})

test('whoever is asked about leaving and stays has the last words saved at once', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await until(at, 'heard.bar?.state === "saved"')
  await at.frame.locator('body').evaluate(() => void (window.cut = true))
  await at.page.keyboard.type('Hafen')
  await until(at, 'heard.bar.state === "failed"')
  await at.frame.locator('body').evaluate(() => {
    window.cut = false
    window.stay()
  })
  await at.frame.locator('body').evaluate(() => new Promise((ready, late) => {
    setInterval(() => window.uploads.length > 0 && ready(), 20)
    setTimeout(() => late(new Error('nothing was saved')), 4000)
  }))
  await until(at, 'heard.bar.state === "saved"')
  await at.page.close()
})
