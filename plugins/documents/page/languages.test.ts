import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { shelf } from './sample.ts'

test('scans read before a language was switched on are read again or left', async () => {
  const quiet = await openPage({ view: 'Shelf', data: shelf(), locale: 'en' })
  expect(quiet.all('Callout')).toHaveLength(0)
  quiet.close()

  const page = await openPage({ view: 'Shelf', data: shelf({ outdated: { count: 12, languages: 'deu fra' } }), locale: 'en' })
  expect(page.all('Text').some(({ children }) => children.join('').startsWith('12 scans'))).toBe(true)
  await page.fire(page.find('Button', 'Read again'), 'press', null)
  expect(page.visits.at(-1)).toMatchObject({ method: 'post', path: '/languages' })
  await page.fire(page.find('Button', 'Leave them'), 'press', null)
  expect(page.all('Callout')).toHaveLength(0)
  page.close()
})
