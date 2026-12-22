import { useGridView } from './useGridView'
import { useT } from '@/i18n'
import type { AdapterContext } from '@/ui/editor/adapter'
import { EMPTY_GRID } from './empty'
import type { GridView } from './types'

export function Status({ session }: AdapterContext) {
  return <StatusView view={useGridView(session, { rows: 1, cols: 1 }, EMPTY_GRID)} />
}

export function StatusView({ view }: { view: GridView }) {
  const t = useT()
  const stats = view.stats
  const number = new Intl.NumberFormat(undefined, { maximumFractionDigits: 4 })
  return (
    <>
      <span data-testid="engine-status-sheet">{view.sheetName}</span>
      <span data-testid="engine-status-selection">{view.ranges.join(', ')}</span>
      {stats.count > 1 ? (
        <span data-testid="engine-status-stats">
          {t('office.grid.count', { n: stats.count })}
          {stats.numeric > 0 ? `  ${t('office.grid.sum', { n: number.format(stats.sum) })}  ${t('office.grid.average', { n: number.format(stats.average ?? 0) })}` : ''}
        </span>
      ) : null}
    </>
  )
}
