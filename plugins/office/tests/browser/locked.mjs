import assert from 'node:assert/strict'
import { readFile, writeFile } from 'node:fs/promises'
import { opened, savedFrom, server, test } from './opened.mjs'

const WORD = 'Kennwort 7'
const LOCKED = [0xd0, 0xcf, 0x11, 0xe0]
const KINDS = { docx: '.sheet', xlsx: '.cells canvas', pptx: '.stage' }

async function unlocked(at, drawn) {
  await at.frame.getByLabel('Diese Datei ist geschützt.').fill(WORD)
  await at.frame.getByRole('button', { name: 'Öffnen' }).click()
  await at.frame.locator(drawn).first().waitFor()
}

const write = async (at, kind, text) => {
  if (kind === 'pptx') await at.press('Neue Folie')
  await at.page.keyboard.type(text)
  if (kind === 'xlsx') await at.page.keyboard.press('Enter')
}

for (const [kind, drawn] of Object.entries(KINDS)) {
  test(`a protected ${kind} stays protected when it is saved`, async () => {
    const at = await opened(`locked.${kind}`, 'input[type=password]')
    await unlocked(at, drawn)
    await write(at, kind, 'geheim')
    const first = await savedFrom(at)
    await write(at, kind, 'mehr')
    const second = await savedFrom(at)
    assert.deepEqual(first.slice(0, 4), LOCKED)
    assert.deepEqual(second.slice(0, 4), LOCKED)
    assert.equal(await at.frame.getByRole('alert').filter({ hasText: 'Kennwort' }).count(), 0)
    if (process.env.KEEP_LOCKED) await writeFile(`${process.env.KEEP_LOCKED}/own.${kind}`, Buffer.from(second))
    await at.page.close()
  })
}

test('a second person who knows the password works on after a save', async () => {
  const first = await opened('locked.xlsx', 'input[type=password]', 'Ada')
  await unlocked(first, KINDS.xlsx)
  await write(first, 'xlsx', 'eins')
  await savedFrom(first)
  const second = await opened('locked.xlsx', 'input[type=password]', 'Ben')
  await unlocked(second, KINDS.xlsx)
  const kept = async () => Buffer.from(await (await fetch(`${server.address}/room/content/locked.xlsx`)).arrayBuffer())
  const before = await kept()
  assert.notDeepEqual(before, await readFile(new URL('./files/locked.xlsx', import.meta.url)))
  await write(second, 'xlsx', 'zwei')
  await second.page.keyboard.press('ControlOrMeta+s')
  let after = before
  while (after.equals(before)) after = await kept()
  assert.deepEqual([...after.subarray(0, 4)], LOCKED)
  await first.page.close()
  await second.page.close()
})

test('the other formats say that they carry no password', async () => {
  const at = await opened('locked.docx', 'input[type=password]')
  await unlocked(at, KINDS.docx)
  await at.frame.getByRole('button', { name: 'Datei', exact: true }).click()
  await at.frame.getByRole('button', { name: 'Exportieren' }).click()
  await at.frame.getByText('Gespeichert als PDF, RTF, HTML, MD und TXT ist sie es nicht.').waitFor()
  if (process.env.KEEP_LOCKED) await at.page.screenshot({ path: `${process.env.KEEP_LOCKED}/pics/locked-export.png` })
  await at.page.close()
})

test('what is made from a protected document says that it has the same password', async () => {
  const at = await opened('locked.docx', 'input[type=password]')
  await unlocked(at, KINDS.docx)
  await at.tab('Sendungen')
  await at.press('Umschläge')
  await at.frame.locator('.dialog').getByText('Die neue Datei hat dasselbe Kennwort wie dieses Dokument.').waitFor()
  await at.page.close()
})

const NEW = 'Neues Wort 9'
const shot = (at, name) => process.env.SHOTS && at.page.screenshot({ path: `${process.env.SHOTS}/${name}.png` })
const info = (at) => at.frame.getByRole('button', { name: 'Datei', exact: true }).click()

async function protect(at, open, words, submit) {
  await at.frame.getByRole('button', { name: open }).click()
  const box = at.frame.locator('.dialog')
  await box.waitFor()
  for (const [number, word] of words.entries()) await box.locator('input[type=password]').nth(number).fill(word)
  await box.getByRole('button', { name: submit }).click()
  return box
}

for (const [file, drawn] of [['report-de.docx', '.sheet'], ['budget-de.xlsx', '.cells canvas'], ['pitch-de.pptx', '.stage']]) {
  test(`${file} gets a password, another one and none`, async () => {
    const at = await opened(file, drawn)
    const last = () => at.frame.locator('body').evaluate(() => window.uploads.at(-1).slice(0, 4))
    await info(at)
    const box = await protect(at, 'Mit Kennwort verschlüsseln …', [NEW, 'anders'], 'Verschlüsseln')
    await box.getByText('Die beiden Kennwörter sind verschieden.').waitFor()
    await shot(at, `protect-${drawn.slice(1, 6)}`)
    await box.locator('input[type=password]').nth(0).fill(NEW)
    await box.locator('input[type=password]').nth(1).fill(NEW)
    await box.getByRole('button', { name: 'Verschlüsseln' }).click()
    await at.gone()
    await at.frame.getByText('Diese Datei lässt sich nur mit ihrem Kennwort öffnen.').waitFor()
    assert.deepEqual(await last(), LOCKED)
    await shot(at, `protected-${drawn.slice(1, 6)}`)
    await protect(at, 'Kennwort entfernen …', [], 'Entfernen')
    await at.frame.getByText('Jeder, der diese Datei bekommt, kann sie öffnen.').waitFor()
    assert.notDeepEqual(await last(), LOCKED)
    await at.page.close()
  })
}

test('nobody protects a file another person has open, and who opens it afterwards is asked', async () => {
  const ada = await opened('budget-de.xlsx', '.cells canvas', 'Ada')
  const ben = await opened('budget-de.xlsx', '.cells canvas', 'Ben')
  await ada.frame.getByRole('button', { name: /Ben/ }).first().waitFor()
  await info(ada)
  const box = await protect(ada, 'Mit Kennwort verschlüsseln …', [NEW, NEW], 'Verschlüsseln')
  await box.getByText(/Jemand anderes hat diese Datei gerade offen/).waitFor()
  await shot(ada, 'protect-others')
  await ben.page.close()
  await ada.page.waitForTimeout(500)
  await box.locator('input[type=password]').nth(0).fill(NEW)
  await box.locator('input[type=password]').nth(1).fill(NEW)
  await box.getByRole('button', { name: 'Verschlüsseln' }).click()
  await ada.gone()
  await ada.frame.getByText('Diese Datei lässt sich nur mit ihrem Kennwort öffnen.').waitFor()
  const late = await opened('budget-de.xlsx', 'input[type=password]', 'Ben')
  await late.frame.getByLabel('Diese Datei ist geschützt.').fill(NEW)
  await late.frame.getByRole('button', { name: 'Öffnen' }).click()
  await late.frame.getByRole('button', { name: /Ada/ }).first().waitFor()
  const kept = async () => Buffer.from(await (await fetch(`${server.address}/room/content/budget-de.xlsx`)).arrayBuffer())
  const before = await kept()
  await write(late, 'xlsx', 'geheim')
  await late.page.keyboard.press('ControlOrMeta+s')
  let after = before
  while (after.equals(before)) after = await kept()
  assert.deepEqual([...before.subarray(0, 4)], LOCKED)
  assert.deepEqual([...after.subarray(0, 4)], LOCKED)
  await ada.page.close()
  await late.page.close()
})
