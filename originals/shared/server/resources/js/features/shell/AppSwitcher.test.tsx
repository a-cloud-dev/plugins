import { expect, test } from 'vitest'
import { drawnIcons, emptyIcons, iconNamesShownAsText, renderWithTheme } from '@/ui/iconAudit'
import { AppSwitcher } from './AppSwitcher'

test('the apps button in the app header draws its icon', () => {
  const html = renderWithTheme(<AppSwitcher apps={[]} current="files" />)
  expect(drawnIcons(html).length).toBeGreaterThan(0)
  expect(emptyIcons(html)).toEqual([])
  expect(iconNamesShownAsText(html)).toEqual([])
})
