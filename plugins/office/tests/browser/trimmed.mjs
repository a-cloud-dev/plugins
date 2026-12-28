import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

const RATE = 8000

function tone(seconds) {
  const samples = Buffer.alloc(seconds * RATE, 128)
  const head = Buffer.alloc(44)
  head.write('RIFF', 0)
  head.writeUInt32LE(36 + samples.length, 4)
  head.write('WAVEfmt ', 8)
  head.writeUInt32LE(16, 16)
  head.writeUInt16LE(1, 20)
  head.writeUInt16LE(1, 22)
  head.writeUInt32LE(RATE, 24)
  head.writeUInt32LE(RATE, 28)
  head.writeUInt16LE(1, 32)
  head.writeUInt16LE(8, 34)
  head.write('data', 36)
  head.writeUInt32LE(samples.length, 40)
  return Buffer.concat([head, samples])
}

const trimOf = (bytes) => part(bytes, 'ppt/slides/slide1.xml').match(/<p14:trim[^>]*>/)?.[0] ?? ''

test('a sound is cut by two marks on its length, with the keys and with typed times', async () => {
  const at = await opened('blank-de.pptx', '.overlay')
  await at.tab('Einfügen')
  const chosen = at.page.waitForEvent('filechooser')
  await at.press('Audio')
  await (await chosen).setFiles({ name: 'ton.wav', mimeType: 'audio/wav', buffer: tone(4) })
  await at.tab('Wiedergabe')
  await at.press('Kürzen')
  const start = at.frame.getByRole('slider', { name: 'Startzeit' })
  const end = at.frame.getByRole('slider', { name: 'Endzeit' })
  await end.waitFor()
  await at.page.setViewportSize({ width: 375, height: 812 })
  assert.ok(await end.isVisible())
  await at.page.setViewportSize({ width: 1440, height: 900 })
  const track = await at.frame.locator('.track').boundingBox()
  const mark = await start.boundingBox()
  await at.page.mouse.move(mark.x + 5, mark.y + 10)
  await at.page.mouse.down()
  await at.page.mouse.move(track.x + track.width / 4, mark.y + 10, { steps: 5 })
  await at.page.mouse.up()
  assert.ok(Math.abs(Number(await start.getAttribute('aria-valuenow')) - 1) < 0.05)
  await end.press('PageDown')
  assert.equal(await end.getAttribute('aria-valuenow'), '3')
  await start.press('End')
  assert.equal(await start.getAttribute('aria-valuenow'), '2.9')
  const box = at.frame.locator('.trimmer').getByRole('spinbutton', { name: 'Startzeit' })
  await box.fill('0,5')
  await box.press('Enter')
  await at.gone()
  const saved = trimOf(await savedFrom(at))
  assert.match(saved, /st="500(\.0*)?"/)
  assert.match(saved, /end="1000(\.0*)?"/)
  await at.frame.locator('.panel').getByRole('spinbutton', { name: 'Einblenden' }).fill('1,5')
  await at.page.keyboard.press('Enter')
  assert.match(part(await savedFrom(at), 'ppt/slides/slide1.xml'), /<p14:fade[^>]*in="1500/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
