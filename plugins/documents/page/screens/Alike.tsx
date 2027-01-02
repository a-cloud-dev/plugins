import { Button, List, ListItem, Stack, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { get, type Row, type Shelf } from '../generated.ts'
import { nameOf } from './said.ts'
import type { Browsing } from './useShelf.ts'
import { NOTHING } from './wanted.ts'

export type Linked = { field: number; id: number; name: string; date: string; sender: number | null; named: string | null }

export function Alike({ row, shelf, browsing }: { row: Row; shelf: Shelf; browsing: Browsing }) {
  const t = useT()
  const { when } = useFormat()
  const [found, setFound] = useState<Linked[] | null>(null)
  const look = async () => {
    const next = await browsing.act.ask<Linked[]>('get', get(`/documents/${row.id}/alike`), {})
    if (next) setFound(next)
  }
  if (found === null) return <Button onPress={() => void look()}>{t('alike')}</Button>
  if (found.length === 0) return <Text tone="muted">{t('alike.none')}</Text>
  return (
    <Stack gap={1}>
      <Text tone="muted">{t('alike')}</Text>
      <List label={t('alike')}>
        {found.map((one) => <ListItem key={one.id} id={String(one.id)} title={nameOf(shelf.senders, one.sender) || one.named || one.name} description={[one.name, when(one.date, 'date')].join(' · ')} onPress={() => browsing.show({ ...NOTHING, one: one.id })} />)}
      </List>
    </Stack>
  )
}
