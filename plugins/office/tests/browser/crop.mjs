import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

async function withPicture() {
  const at = await opened('blank-de.docx', '.sheet')
  await at.tab('Einfügen')
  const chosen = at.page.waitForEvent('filechooser')
  await at.press('Bilder')
  await (await chosen).setFiles(new URL('files/four.png', import.meta.url).pathname)
  await at.frame.locator('.object').waitFor()
  return at
}

async function pull(at, grip, dx, dy) {
  const box = await at.frame.locator(`.cut .${grip}`).boundingBox()
  const [x, y] = [box.x + box.width / 2, box.y + box.height / 2]
  await at.page.mouse.move(x, y)
  await at.page.mouse.down()
  await at.page.mouse.move(x + dx, y + dy, { steps: 4 })
  await at.page.mouse.up()
}

const cutIn = async (at) => {
  const [, sides] = part(await savedFrom(at), 'word/document.xml').match(/<a:srcRect([^>]*)\/>/) ?? [null, '']
  return Object.fromEntries([...sides.matchAll(/(\w)="(\d+)"/g)].map(([, side, share]) => [side, Number(share) / 1000]))
}

test('a picture in a document is cropped by its edges, and a second time from where it stood', async () => {
  const at = await withPicture()
  const object = at.frame.locator('.object')
  const before = await object.boundingBox()
  await at.tab('Bildformat')
  await at.press('Zuschneiden')
  await pull(at, 'e', -before.width / 4, 0)
  await pull(at, 's', 0, -before.height / 2)
  await at.page.keyboard.press('Enter')
  await object.waitFor()
  await at.frame.locator('body').evaluate((_, most) => new Promise((ready) => setInterval(() => document.querySelector('.object')?.getBoundingClientRect().width < most && ready(), 20)), before.width * 0.9)
  const after = await object.boundingBox()
  assert.ok(Math.abs(after.width - before.width * 0.75) < 3 && Math.abs(after.height - before.height / 2) < 3, JSON.stringify([before, after]))
  const cut = await cutIn(at)
  assert.ok(Math.abs(cut.r - 25) < 1 && Math.abs(cut.b - 50) < 1, JSON.stringify(cut))
  await at.press('Zuschneiden')
  const whole = await at.frame.locator('.cropping canvas').boundingBox()
  assert.ok(Math.abs(whole.width - before.width) < 3 && Math.abs(whole.height - before.height) < 3)
  await at.frame.locator('.crop-bar').getByRole('button', { name: 'Abbrechen' }).click()
  await object.waitFor()
  assert.deepEqual(await object.boundingBox(), after)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})

test('a picture on a slide is cropped with the same handles', async () => {
  const at = await opened('pitch-de.pptx', '.stage')
  await at.tab('Einfügen')
  const chosen = at.page.waitForEvent('filechooser')
  await at.press('Bilder')
  await (await chosen).setFiles(new URL('files/four.png', import.meta.url).pathname)
  await at.tab('Bildformat')
  await at.press('Zuschneiden')
  const whole = await at.frame.locator('.cropping canvas').boundingBox()
  await pull(at, 'e', -whole.width / 2, 0)
  await at.frame.locator('.crop-bar').getByRole('button', { name: 'Zuschneiden' }).click()
  await at.frame.locator('.cropping').waitFor({ state: 'detached' })
  const [, sides] = part(await savedFrom(at), 'ppt/slides/slide1.xml').match(/<a:srcRect([^>]*)\/>/) ?? [null, '']
  assert.match(sides, /r="(49|50)\d{3}"/)
  assert.deepEqual(at.refused, [])
  await at.page.close()
})
