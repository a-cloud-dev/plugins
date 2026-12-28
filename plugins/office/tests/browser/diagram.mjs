import assert from 'node:assert/strict'
import { opened, savedFrom, test } from './opened.mjs'
import { part } from './zip.mjs'

async function drawn() {
  const at = await opened('blank-de.pptx', '.overlay')
  await at.tab('Einfügen')
  await at.press('Diagrammgrafik')
  await at.frame.getByRole('button', { name: 'Einfacher Prozess' }).click()
  await at.frame.locator('.ribbon .context').first().waitFor()
  return at
}

async function enter(at) {
  const box = await at.frame.locator('.framed').first().boundingBox()
  await at.page.mouse.dblclick(box.x + 40, box.y + box.height / 2)
  await at.page.waitForTimeout(500)
}

const written = async (at) => {
  const file = await savedFrom(at)
  return [part(file, 'ppt/diagrams/data1.xml'), part(file, 'ppt/diagrams/drawing1.xml')].map(String)
}

test('what a person writes and paints in a shape of a diagram is there after a point is added', async () => {
  const at = await drawn()
  await enter(at)
  await at.page.keyboard.press('ControlOrMeta+a')
  await at.page.keyboard.type('Selbst geschrieben')
  await at.page.keyboard.press('ControlOrMeta+a')
  await at.page.keyboard.press('ControlOrMeta+b')
  await at.tab('Diagrammgrafik')
  await at.press('Form hinzufügen')
  await at.page.waitForTimeout(500)
  const [points, picture] = await written(at)
  assert.match(points, /Selbst geschrieben/)
  assert.match(points, /Selbst geschrieben.*Neu.*Text/s)
  assert.match(picture, /b="1"[^>]*>(?:(?!<a:t>).)*<a:t>Selbst geschrieben/s)
  await at.press('Grafik zurücksetzen')
  await at.page.waitForTimeout(500)
  const [kept, plain] = await written(at)
  assert.match(kept, /Selbst geschrieben/)
  assert.doesNotMatch(plain, /b="1"/)
  await at.page.close()
})

test('the colours and styles of a diagram mark what holds now', async () => {
  const at = await drawn()
  await at.tab('Diagrammgrafik')
  for (const [menu, usual, other] of [['Farben ändern', 'Farbig', 'Akzent 3'], ['Formatvorlagen', 'Einfache Füllung', 'Intensiver Effekt']]) {
    const pressed = at.frame.locator('.popup [aria-pressed=true]')
    await at.press(menu)
    assert.deepEqual(await pressed.evaluateAll((all) => all.map((one) => one.ariaLabel)), [usual])
    await at.frame.locator('.popup').getByRole('button', { name: other, exact: true }).click()
    await at.page.waitForTimeout(400)
    await at.press(menu)
    assert.deepEqual(await pressed.evaluateAll((all) => all.map((one) => one.ariaLabel)), [other])
    await at.page.keyboard.press('Escape')
  }
  await at.page.close()
})

test('who stands in a shape moves that point down a level and up again', async () => {
  const at = await drawn()
  await enter(at)
  await at.tab('Diagrammgrafik')
  await at.press('Form hinzufügen')
  await at.press('Textbereich')
  const lines = at.frame.getByLabel('Punkte')
  const told = async (wanted) => {
    let now = ''
    for (let tries = 0; tries < 30 && now !== wanted; tries += 1) {
      await at.page.waitForTimeout(100)
      now = await lines.inputValue()
    }
    assert.equal(now, wanted)
  }
  const [first, ...rest] = ['Erstens', 'Zweitens', 'Drittens']
  const flat = [first, 'Neu', ...rest].join('\n')
  await told(flat)
  await at.press('Tiefer stufen')
  await told([first, '\tNeu', ...rest].join('\n'))
  await at.press('Höher stufen')
  await told(flat)
  await at.press('Nach unten')
  await told([first, rest[0], 'Neu', ...rest.slice(1)].join('\n'))
  await at.page.close()
})

test('the pictures of the layouts show the whole diagram, also to who stands in a shape', async () => {
  const at = await drawn()
  await at.tab('Diagrammgrafik')
  const shown = () => at.frame.locator('.look[aria-pressed=true] canvas').first().evaluate((canvas) => canvas.toDataURL())
  await at.page.waitForTimeout(1000)
  const whole = await shown()
  await enter(at)
  await at.tab('Diagrammgrafik')
  await at.page.waitForTimeout(1000)
  assert.ok((await shown()) === whole)
  await at.page.close()
})
