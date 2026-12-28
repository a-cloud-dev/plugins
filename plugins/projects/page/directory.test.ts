import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'
import { frame, project } from './samples.ts'

test('a project says its open issues in its one line, on a phone without the lead', async () => {
  const lineOf = async (narrow: boolean) => {
    const page = await openPage({ view: 'Directory', data: { frame, found: [project], forms: [], q: '', archived: false }, narrow })
    const { description, meta } = page.find('ListItem', 'Website').props
    page.close()
    return [description, meta]
  }
  expect(await lineOf(true)).toEqual(['WEB · Board · 2 open', undefined])
  expect(await lineOf(false)).toEqual(['WEB · Board · 2 open · Maya', undefined])
})
