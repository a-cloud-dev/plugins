import { Button, Row } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { Found } from './types.ts'

export const PAGE_ROWS = 50

type Turn = 'previous' | 'next'

export function paging({ offset, page }: Found, onPage: (offset: number) => void) {
  if (page.total <= PAGE_ROWS) return {}
  return {
    page: { from: offset + 1, to: Math.min(offset + PAGE_ROWS, page.total), total: page.total },
    onPage: (turn: Turn) => onPage(turn === 'next' ? offset + PAGE_ROWS : Math.max(0, offset - PAGE_ROWS)),
  }
}

export function Pager({ found, onPage }: { found: Found; onPage: (offset: number) => void }) {
  const t = useText()
  const { offset, page } = found
  if (page.total <= PAGE_ROWS) return null
  return (
    <Row gap={3}>
      <Button variant="outlined" disabled={offset === 0} onPress={() => onPage(Math.max(0, offset - PAGE_ROWS))}>{t('prj.list.previous')}</Button>
      <Button variant="text" disabled>{`${offset + 1}–${Math.min(offset + PAGE_ROWS, page.total)} / ${page.total}`}</Button>
      <Button variant="outlined" disabled={offset + PAGE_ROWS >= page.total} onPress={() => onPage(offset + PAGE_ROWS)}>{t('prj.list.next')}</Button>
    </Row>
  )
}
