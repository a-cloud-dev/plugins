import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

test('starts', async () => {
  const page = await openPage({ view: 'Home', data: { frame: { spaces: [], space: null, page: null, tree: [], crumbs: [] }, visited: [], starred: [], updated: [], drafts: [] } })
  expect(page.find('Empty').props.title).toBe('Start your knowledge base')
  page.close()
})
