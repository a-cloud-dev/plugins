import { Button, Callout, Dialog, Row as Line, Stack, Switch, Text, useFormat, useT } from '@a-cloud/ui'
import { put, type Shelf } from '../generated.ts'
import type { Browsing } from './useShelf.ts'
import type { Uploads } from './useUploads.ts'

export function useOthers({ desk }: Shelf): string {
  const t = useT()
  const { fill } = useFormat()
  if (!desk || desk.others === 0) return ''
  return desk.others === 1 ? t('desk.other') : fill('desk.others', { count: String(desk.others) })
}

export function Desk({ shelf, browsing, uploads, onClose }: { shelf: Shelf; browsing: Browsing; uploads: Uploads; onClose: () => void }) {
  const t = useT()
  const others = useOthers(shelf)
  const { desk } = shelf
  return (
    <Dialog title={t('desk')} open={!uploads.isAsking} onClose={onClose}>
      <Stack gap={4}>
        <Text tone="muted">{t('desk.text')}</Text>
        <Line gap={2} wrap>
          <Text>{desk?.name ?? t('filing.nowhere')}</Text>
          <Button onPress={uploads.ask}>{t(desk ? 'filing.other' : 'filing.choose')}</Button>
        </Line>
        {desk ? <Switch label={t('desk.tags')} checked={desk.tags} onChange={(tags) => void browsing.act.run('put', put('/desk'), { tags })} /> : null}
        {desk ? <Text tone="muted" size="small">{t('desk.tags.text')}</Text> : null}
        {others ? <Callout tone="info">{others}</Callout> : null}
      </Stack>
    </Dialog>
  )
}
