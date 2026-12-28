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
  await write(second, 'xlsx', 'zwei')
  await savedFrom(second)
  const kept = Buffer.from(await (await fetch(`${server.address}/room/content/locked.xlsx`)).arrayBuffer())
  assert.deepEqual([...kept.subarray(0, 4)], LOCKED)
  assert.notDeepEqual(kept, await readFile(new URL('./files/locked.xlsx', import.meta.url)))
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
