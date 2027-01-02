import { type Act, Dialog, Empty, List, ListItem, SearchField, Stack, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import { get } from '../generated.ts'
import type { Linked } from './Alike.tsx'

const PAUSE = 300

export function Adding({ act, first, held, onAdd, onClose }: { act: Act; first: number; held: number[]; onAdd: (id: number) => void; onClose: () => void }) {
  const t = useT()
  const { when } = useFormat()
  const [words, setWords] = useState('')
  const [found, setFound] = useState<Linked[]>([])
  useEffect(() => {
    let isLate = false
    const timer = setTimeout(async () => {
      const next = await act.ask<Linked[]>('get', get(`/documents/${first}/linkable`), { words })
      if (next && !isLate) setFound(next)
    }, PAUSE)
    return () => {
      isLate = true
      clearTimeout(timer)
    }
  }, [words])
  const fitting = found.filter(({ id, name }) => !held.includes(id) && name.toLowerCase().endsWith('.pdf'))
  return (
    <Dialog title={t('bind.add')} open onClose={onClose}>
      <Stack gap={3}>
        <SearchField label={t('search')} value={words} onChange={setWords} autoFocus />
        {fitting.length === 0 ? <Empty icon="search" title={t('empty')} /> : null}
        <List label={t('bind.add')}>
          {fitting.map(({ id, name, date }) => <ListItem key={id} id={String(id)} title={name} description={when(date, 'date')} onPress={() => onAdd(id)} />)}
        </List>
      </Stack>
    </Dialog>
  )
}
