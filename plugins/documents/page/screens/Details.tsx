import { Button, Callout, DateField, FileLink, List, ListItem, MultiSelectField, Properties, Property, SidePanel, Stack, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { get, post, type Named, type Row, type Shelf } from '../generated.ts'
import { useSaid } from './Rows.tsx'
import type { Browsing } from './useShelf.ts'
import { NOTHING } from './wanted.ts'

type Read = { pages: { number: number; text: string; unread: boolean }[]; more: number | null }
type One = { label: string; value: number | null; options: Named[]; onName: (name: string) => void }

const optionsOf = (names: Named[]) => names.map(({ id, name }) => ({ value: String(id), label: name }))

function OneOf({ label, value, options, onName }: One) {
  const chosen = value === null ? [] : [String(value)]
  const change = (values: readonly string[]) => {
    const next = values.find((one) => !chosen.includes(one))
    onName(options.find(({ id }) => String(id) === next)?.name ?? '')
  }
  return <MultiSelectField label={label} values={chosen} options={optionsOf(options)} onChange={change} onCreate={onName} />
}

function Reading({ row, browsing }: { row: Row; browsing: Browsing }) {
  const t = useT()
  const { fill } = useFormat()
  const [read, setRead] = useState<Read | null>(null)
  const more = async (from: number) => {
    const next = await browsing.act.ask<Read>('get', get(`/documents/${row.id}/text`), { from: String(from) })
    if (next) setRead({ more: next.more, pages: [...(read?.pages ?? []), ...next.pages] })
  }
  if (!read) return <Button onPress={() => void more(0)}>{t('text.show')}</Button>
  return (
    <Stack gap={3}>
      {read.pages.map((page) => (
        <Stack key={page.number} gap={1}>
          <Text tone="muted">{fill('page', { number: String(page.number) })}</Text>
          {page.text ? page.text.split('\n').map((line, at) => <Text key={at}>{line}</Text>) : <Text tone="subtle">{t(page.unread ? 'text.unread' : 'text.empty')}</Text>}
        </Stack>
      ))}
      {read.more === null ? null : <Button onPress={() => void more(read.more ?? 0)}>{t('text.more')}</Button>}
    </Stack>
  )
}

export function Details({ row, shelf, browsing }: { row: Row; shelf: Shelf; browsing: Browsing }) {
  const t = useT()
  const { fill } = useFormat()
  const said = useSaid()
  const { act } = browsing
  const ids = [row.id]
  const set = (fields: object) => void act.run('post', post('/fields'), { ids, fields })
  const tag = (name: string, on: boolean) => void act.run('post', post('/tags'), { ids, tag: name, on })
  const change = (values: readonly string[]) => {
    for (const { id, name } of shelf.tags) {
      const isOn = values.includes(String(id))
      if (isOn !== row.tags.includes(id)) tag(name, isOn)
    }
  }
  const trouble = said(row)
  return (
    <SidePanel label={row.name} onClose={() => browsing.setOpen(null)}>
      <Stack gap={4}>
        <List label={t('document')} tiles>
          <ListItem title={row.name} leading={[{ kind: 'preview', file: row.file, version: row.version }]} trailing={[{ kind: 'place', file: row.file }]} />
        </List>
        {trouble ? <Callout tone={row.state === 'failed' || row.reason ? 'warning' : 'info'}>{trouble}</Callout> : null}
        {row.copies > 1 ? (
          <Callout tone="info">
            {fill('copies', { count: String(row.copies) })}
            <Button onPress={() => browsing.show({ ...NOTHING, show: 'twice' })}>{t('copies.show')}</Button>
          </Callout>
        ) : null}
        <FileLink label={t('open')} node={Number(row.file)} name={row.name} variant="filled" />
        <Properties>
          <Property label={t('sender')}><OneOf label={t('sender')} value={row.sender} options={shelf.senders} onName={(sender) => set({ sender })} /></Property>
          <Property label={t('kind')}><OneOf label={t('kind')} value={row.kind} options={shelf.kinds} onName={(kind) => set({ kind })} /></Property>
          <Property label={t('date')}><DateField label={t('date')} value={row.date} onChange={(date) => set({ date })} /></Property>
          <Property label={t('tags')}><MultiSelectField label={t('tags')} values={row.tags.map(String)} options={optionsOf(shelf.tags)} onChange={change} onCreate={(name) => tag(name, true)} /></Property>
          <Property label={t('pages')}><Text>{String(row.pages)}</Text></Property>
        </Properties>
        <Reading key={row.id} row={row} browsing={browsing} />
      </Stack>
    </SidePanel>
  )
}
