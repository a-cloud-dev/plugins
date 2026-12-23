import type { Words } from '../core/words.ts'
import { gridOf } from '../core/tables.ts'
import { workbookOf, type Sheet } from '../core/workbook.ts'
import type { Bytes, Content } from './model.ts'
import type { Session } from './session.ts'

export async function spreadsheetOf(session: Session, say: (words: Words) => string, told: (page: number) => void): Promise<Bytes | null> {
  if (!(await session.ready())) return null
  const { pages, state } = session.store.get().view
  if (state && !state.allows.copy) return session.refuse('not_permitted'), null
  const sheets: Sheet[] = []
  for (const [page, { turned }] of pages.entries()) {
    told(page + 1)
    const found = await session.ask<Content>({ ask: 'content', page })
    const grid = gridOf((found?.blocks ?? []).map((block) => ({ ...block, turned: turned - block.turned })))
    if (grid.rows.length > 0) sheets.push({ name: say([`Page ${page + 1}`, `Seite ${page + 1}`]), grid })
  }
  return sheets.length > 0 ? workbookOf(sheets) : (session.refuse('no_text'), null)
}
