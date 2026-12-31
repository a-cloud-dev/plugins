import { AppHeader, Button, Callout, Page, Row, Select, Stack, Surface, Text, TextField, Toast, useFormat, useState, useSurface, useT } from '@a-cloud/ui'
import { put, type Numbers } from '../generated.ts'
import { checked, FORMATS, MOST_SHEETS, sheetsOf, startOf, written, type Order } from './numbers.ts'
import type { Browsing } from './useShelf.ts'

export function Labels({ archive, browsing, onClose }: { archive: Numbers; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const surface = useSurface()
  const [order, setOrder] = useState<Order>(() => startOf(archive))
  const { act } = browsing
  const { prefix, printed } = archive
  const { first, last, sheets, place, places } = checked(order)
  const isReady = first !== null && sheets !== null && place !== null
  const set = (change: Partial<Order>) => setOrder({ ...order, ...change })
  const wrong = (value: number | null, most: number) => (value === null ? fill('labels.wrong', { most: String(most) }) : undefined)
  const print = async () => {
    if (await act.run('put', put('/archive'), { on: true, prefix, printed: last })) surface.send('print')
  }
  return (
    <Page title={t('labels')}>
      <AppHeader title={t('labels')} back={t('all')} onBack={onClose}>
        <Button variant="filled" disabled={!isReady || act.busy} onPress={() => void print()}>{t('labels.print')}</Button>
      </AppHeader>
      <Stack gap={4}>
        <Select label={t('labels.format')} value={order.format} options={FORMATS.map((value) => ({ value, label: t(`labels.${value}`) }))} onChange={(format) => set({ format, place: '1' })} />
        <Row gap={3} cross="end">
          <TextField label={t('labels.first')} value={order.first} error={wrong(first, 999_999_999)} onChange={(next) => set({ first: next })} />
          <TextField label={t('labels.sheets')} value={order.sheets} error={wrong(sheets, MOST_SHEETS)} onChange={(next) => set({ sheets: next })} />
          <TextField label={t('labels.place')} value={order.place} error={wrong(place, places)} onChange={(next) => set({ place: next })} />
        </Row>
        <Text>{isReady ? fill('labels.range', { first: written(prefix, first), last: written(prefix, last) }) : ''}</Text>
        {printed > 0 ? <Text tone="muted">{fill('labels.printed', { last: written(prefix, printed) })}</Text> : null}
        <Callout>{t('labels.text')}</Callout>
        {isReady ? <Surface name="labels" label={t('labels.whole')} surface={surface} height="content" data={{ format: order.format, sheets: sheetsOf(prefix, order), skipped: place - 1 }} /> : null}
      </Stack>
      {act.message ? <Toast key={act.message} message={act.message} /> : null}
    </Page>
  )
}
