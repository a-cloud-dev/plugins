import assert from 'node:assert/strict'
import { opened, test } from './opened.mjs'

const OPENERS = '.ribbon [aria-haspopup=menu]:not(:disabled), .ribbon [aria-haspopup=dialog]:not(:disabled)'

async function faultsOf(openers) {
  const drawn = () => new Promise((next) => requestAnimationFrame(() => requestAnimationFrame(next)))
  const faults = []
  let seen = 0
  for (const tab of [...document.querySelectorAll('.ribbon [role=tab]')]) {
    tab.click()
    await drawn()
    for (const opener of [...document.querySelectorAll(openers)]) {
      if (!opener.isConnected) continue
      opener.click()
      await drawn()
      const popup = document.querySelector('[data-popup]')
      const name = `${tab.textContent}: ${popup?.getAttribute('aria-label')}`
      if (!popup) faults.push(`${tab.textContent}: ${opener.getAttribute('aria-label')} opens nothing`)
      else {
        seen += 1
        if (popup.getAttribute('role') !== opener.getAttribute('aria-haspopup')) faults.push(`${name} is something else than its button says`)
        const inMenu = [...popup.parentElement.querySelectorAll('[role=menu] :is(button, input, select)')]
        if (inMenu.some((choice) => !choice.getAttribute('role')?.startsWith('menuitem'))) faults.push(`${name} holds more than a menu may`)
        if ([...popup.querySelectorAll('[role^=menuitem]')].some((choice) => !choice.closest('[role=menu]'))) faults.push(`${name} has an entry without a menu`)
        if ([...popup.querySelectorAll('button')].some((choice) => !(choice.getAttribute('aria-label') ?? choice.textContent).trim())) faults.push(`${name} has a button without a name`)
      }
      opener.click()
      await drawn()
    }
  }
  return { faults, seen }
}

for (const [file, drawn] of [['blank-de.docx', '.sheet'], ['blank-de.xlsx', '.cells canvas'], ['pitch-de.pptx', '.stage']]) {
  test(`every menu of ${file} is one for a screen reader too`, async () => {
    const at = await opened(file, drawn)
    const { faults, seen } = await at.frame.locator('body').evaluate((_, call) => new Function(`return (${call.run})(${JSON.stringify(call.openers)})`)(), { run: faultsOf.toString(), openers: OPENERS })
    assert.deepEqual(faults, [])
    assert.ok(seen > 25, `${seen} menus`)
    await at.page.close()
  })
}

test('the arrow keys walk through the colours as they stand', async () => {
  const at = await opened('blank-de.docx', '.sheet')
  await at.frame.locator('.ribbon').getByRole('button', { name: 'Schriftfarbe', exact: true }).click()
  const { keyboard } = at.page
  const chips = at.frame.locator('.palette .chip')
  await chips.first().focus()
  for (const key of ['ArrowRight', 'ArrowRight', 'ArrowDown', 'ArrowDown', 'ArrowLeft']) await keyboard.press(key)
  const place = await chips.evaluateAll((all) => all.indexOf(document.activeElement))
  assert.equal(place, 21)
  await keyboard.press('Escape')
  await at.page.close()
})

test('a group cut off at the end of the ribbon is reached by an arrow', async () => {
  const at = await opened('report-de.docx', '.sheet')
  await at.page.setViewportSize({ width: 768, height: 900 })
  await at.tab('Überprüfen')
  const last = at.frame.locator('.panel').getByRole('button', { name: 'Schützen' })
  const right = () => last.evaluate((button) => innerWidth - button.getBoundingClientRect().right)
  await at.frame.getByRole('button', { name: 'Menüband nach rechts schieben' }).click()
  await at.frame.getByRole('button', { name: 'Menüband nach links schieben' }).waitFor()
  assert.ok((await right()) >= 0)
  await at.tab('Start')
  await at.frame.locator('.end').waitFor({ state: 'detached' })
  await at.page.close()
})
