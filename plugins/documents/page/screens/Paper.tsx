import { Surface, useMemo, useT, type useSurface } from '@a-cloud/ui'
import type { Row } from '../generated.ts'
import type { Browsing } from './useShelf.ts'
import { useWritten } from './useWritten.ts'

const fileOf = ({ id }: Row) => `paper-${id}`

export function Paper({ row, next, browsing, surface, onKey, height }: { row: Row; browsing: Browsing; next: Row | undefined; surface: ReturnType<typeof useSurface>; onKey: (keys: string) => void; height: 'fill' }) {
  const t = useT()
  const text = useWritten(row, browsing)
  const words = useMemo(
    () => ({
      locked: t('reason.locked'),
      damaged: t('reason.damaged'),
      unloaded: t('paper.unloaded'),
      loading: t('paper.loading'),
      pages: t('paper'),
      page: t('page'),
      of: t('paper.of'),
      back: t('paper.back'),
      on: t('paper.on'),
      closer: t('paper.closer'),
      wider: t('paper.wider'),
      empty: t('text.empty'),
    }),
    [t],
  )
  const files = Object.fromEntries([row, next].filter((one) => one !== undefined).map((one) => [fileOf(one), fileOf(one)]))
  return <Surface name="paper" label={t('paper')} surface={surface} height={height} files={files} data={{ file: fileOf(row), version: row.version, look: row.look, text, next: next?.look === 'pages' ? fileOf(next) : '', words }} onMessage={({ type, data }) => (type === 'key' ? onKey(String(data)) : undefined)} />
}
