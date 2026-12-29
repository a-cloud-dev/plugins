import { Surface, useMemo, useT, type useSurface } from '@a-cloud/ui'
import type { Row } from '../generated.ts'

const fileOf = ({ id }: Row) => `paper-${id}`

export function Paper({ row, next, surface, onKey, height }: { row: Row; next: Row | undefined; surface: ReturnType<typeof useSurface>; onKey: (keys: string) => void; height: 'fill' | number }) {
  const t = useT()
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
    }),
    [t],
  )
  const files = Object.fromEntries([row, next].filter((one) => one !== undefined).map((one) => [fileOf(one), fileOf(one)]))
  return <Surface name="paper" label={t('paper')} surface={surface} height={height} files={files} data={{ file: fileOf(row), version: row.version, next: next ? fileOf(next) : '', words }} onMessage={({ type, data }) => (type === 'key' ? onKey(String(data)) : undefined)} />
}
