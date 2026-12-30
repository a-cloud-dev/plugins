import { Button, Dialog, Empty, List, ListItem, Menu, Properties, Property, SearchField, Stack, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import { get, post, type OwnField, type Row, type Shelf } from '../generated.ts'
import { OwnInput } from './OwnInput.tsx'
import { useOwn } from './own.ts'
import { nameOf } from './said.ts'
import type { Browsing } from './useShelf.ts'
import { NOTHING } from './wanted.ts'

const PAUSE = 300
const MOST_ENTRIES = 50

type Linked = { field: number; id: number; name: string; date: string; sender: number | null; named: string | null }
type Shown = { row: Row; shelf: Shelf; browsing: Browsing }

function Linking({ row, shelf, browsing, onLink, onClose }: Shown & { onLink: (other: number) => void; onClose: () => void }) {
  const t = useT()
  const { when } = useFormat()
  const [words, setWords] = useState('')
  const [found, setFound] = useState<Linked[]>([])
  useEffect(() => {
    let isLate = false
    const timer = setTimeout(async () => {
      const next = await browsing.act.ask<Linked[]>('get', get(`/documents/${row.id}/linkable`), { words })
      if (next && !isLate) setFound(next)
    }, PAUSE)
    return () => {
      isLate = true
      clearTimeout(timer)
    }
  }, [words])
  return (
    <Dialog title={t('link.add')} open onClose={onClose}>
      <Stack gap={3}>
        <SearchField label={t('search')} value={words} onChange={setWords} autoFocus />
        {found.length === 0 ? <Empty icon="search" title={t('empty')} /> : null}
        <List label={t('link.add')}>
          {found.map((one) => <ListItem key={one.id} id={String(one.id)} title={nameOf(shelf.senders, one.sender) || one.named || one.name} description={[one.name, when(one.date, 'date')].join(' · ')} onPress={() => onLink(one.id)} />)}
        </List>
      </Stack>
    </Dialog>
  )
}

function Links({ field, links, onAdd, onDrop, ...shown }: Shown & { field: OwnField; links: Linked[]; onAdd: () => void; onDrop: (other: number) => void }) {
  const t = useT()
  const { when } = useFormat()
  const { shelf, browsing } = shown
  return (
    <Property label={field.name}>
      <Stack gap={1}>
        {links.length > 0 ? (
          <List label={field.name}>
            {links.map((one) => (
              <ListItem
                key={one.id}
                id={String(one.id)}
                title={nameOf(shelf.senders, one.sender) || one.named || one.name}
                description={when(one.date, 'date')}
                onPress={() => browsing.show({ ...NOTHING, one: one.id })}
                actions={[{ id: 'drop', label: t('link.drop'), icon: 'close' }]}
                onAction={() => onDrop(one.id)}
              />
            ))}
          </List>
        ) : null}
        <Button variant="text" onPress={onAdd}>{t('link.add')}</Button>
      </Stack>
    </Property>
  )
}

export function OwnValues(shown: Shown) {
  const t = useT()
  const { typed, read } = useOwn()
  const { row, shelf, browsing } = shown
  const { act } = browsing
  const [links, setLinks] = useState<Linked[]>([])
  const [added, setAdded] = useState<number[]>([])
  const [linking, setLinking] = useState<number | null>(null)
  const hasLinks = shelf.fields.some(({ sort }) => sort === 'link')
  const load = async () => {
    const next = await act.ask<Linked[]>('get', get(`/documents/${row.id}/links`), {})
    if (next) setLinks(next)
  }
  useEffect(() => {
    if (hasLinks) void load()
  }, [row.id, hasLinks])
  if (shelf.fields.length === 0) return null
  const textOf = (id: number) => row.own.find(({ field }) => field === id)?.text ?? ''
  const isShown = ({ id }: OwnField) => added.includes(id) || textOf(id) !== '' || links.some(({ field }) => field === id)
  const here = shelf.fields.filter(isShown)
  const missing = shelf.fields.filter((field) => !isShown(field)).slice(0, MOST_ENTRIES)
  const set = (field: OwnField, value: string) => {
    const text = read(field, value)
    if (text === null) return act.say(t('own.wrong'))
    void act.run('post', post('/values'), { ids: [row.id], field: field.id, text })
  }
  const link = async (field: number, other: number, on: boolean) => {
    setLinking(null)
    if (await act.run('post', post('/links'), { id: row.id, field, other, on })) await load()
  }
  const add = (id: number) => {
    setAdded([...added, id])
    if (shelf.fields.find((field) => field.id === id)?.sort === 'link') setLinking(id)
  }
  return (
    <Stack gap={2}>
      {here.length > 0 ? (
        <Properties>
          {here.map((field) =>
            field.sort === 'link' ? (
              <Links key={field.id} {...shown} field={field} links={links.filter((one) => one.field === field.id)} onAdd={() => setLinking(field.id)} onDrop={(other) => void link(field.id, other, false)} />
            ) : (
              <Property key={field.id} label={field.name}><OwnInput field={field} value={typed(field, textOf(field.id))} onChange={(value) => set(field, value)} /></Property>
            ),
          )}
        </Properties>
      ) : null}
      {missing.length > 0 ? <Menu label={t('own.fill')} items={missing.map(({ id, name }) => ({ id: String(id), label: name }))} onChoose={(id) => add(Number(id))} /> : null}
      {linking === null ? null : <Linking {...shown} onLink={(other) => void link(linking, other, true)} onClose={() => setLinking(null)} />}
    </Stack>
  )
}
