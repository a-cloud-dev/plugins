import { Button, DateField, Dialog, IconButton, Popover, Row, Select, Stack, TextField, ToggleChip, useFormat, useState, useT } from '@a-cloud/ui'
import { post, type Named, type Order, type Shelf } from '../generated.ts'
import type { Browsing } from './useShelf.ts'
import { isNarrowed, NOTHING } from './wanted.ts'

const ORDERS: Order[] = ['newest', 'oldest', 'name', 'added']

const MANY = 12

type Given = { label: string; value: number | null; options: Named[]; onChange: (value: number | null) => void }

function One({ label, value, options, onChange }: Given) {
  const { fill } = useFormat()
  if (options.length === 0 && value === null) return null
  const all = { value: '', label: fill('every', { name: label }) }
  return <Select label={label} compact search={options.length > MANY} value={value === null ? '' : String(value)} onChange={(next) => onChange(next === '' ? null : Number(next))} options={[all, ...options.map(({ id, name }) => ({ value: String(id), label: name }))]} />
}

function KeepView({ shelf, browsing }: { shelf: Shelf; browsing: Browsing }) {
  const t = useT()
  const [name, setName] = useState<string | null>(null)
  const keep = async () => {
    if (await browsing.act.run('post', post('/views'), { name: name ?? '', wanted: shelf.wanted }, { done: 'view.kept' })) setName(null)
  }
  return (
    <>
      <Button onPress={() => setName('')}>{t('view.keep')}</Button>
      <Dialog title={t('view.keep')} open={name !== null} onClose={() => setName(null)} confirm={{ label: t('save'), disabled: !name?.trim() }} onConfirm={() => void keep()}>
        <TextField label={t('view.name')} value={name ?? ''} onChange={setName} autoFocus />
      </Dialog>
    </>
  )
}

export function Filters({ shelf, browsing, tiles, onTiles }: { shelf: Shelf; browsing: Browsing; tiles: boolean; onTiles: (tiles: boolean) => void }) {
  const t = useT()
  const { wanted, senders, kinds, tags, folders } = shelf
  const { narrow, show } = browsing
  const { when } = useFormat()
  const day = (value: string | null) => (value ? when(value, 'date') : '…')
  const isDated = wanted.from !== null || wanted.to !== null
  return (
    <Row gap={2} wrap>
      <One label={t('sender')} value={wanted.sender} options={senders} onChange={(sender) => narrow({ sender })} />
      <One label={t('kind')} value={wanted.kind} options={kinds} onChange={(kind) => narrow({ kind })} />
      <One label={t('tag')} value={wanted.tag} options={tags} onChange={(tag) => narrow({ tag })} />
      {folders.length > 1 ? <One label={t('folder')} value={wanted.place} options={folders} onChange={(place) => narrow({ place })} /> : null}
      <Popover label={isDated ? `${day(wanted.from)} – ${day(wanted.to)}` : t('period')}>
        <Stack gap={3}>
          <DateField label={t('from')} value={wanted.from ?? ''} onChange={(from) => narrow({ from: from || null })} />
          <DateField label={t('to')} value={wanted.to ?? ''} onChange={(to) => narrow({ to: to || null })} />
        </Stack>
      </Popover>
      {wanted.show ? <ToggleChip label={t(wanted.show === 'twice' ? 'twice' : 'unread')} pressed onChange={() => narrow({ show: null })} /> : null}
      <Select label={t('order')} compact value={wanted.order ?? 'newest'} onChange={(order) => narrow({ order: ORDERS.find((one) => one === order) ?? null })} options={ORDERS.map((value) => ({ value, label: t(`order.${value}`) }))} />
      <IconButton icon={tiles ? 'list' : 'board'} label={t(tiles ? 'rows' : 'tiles')} onPress={() => onTiles(!tiles)} />
      {isNarrowed(wanted) ? <KeepView shelf={shelf} browsing={browsing} /> : null}
      {isNarrowed({ ...wanted, words: '' }) ? <Button onPress={() => show({ ...NOTHING, words: wanted.words, order: wanted.order })}>{t('clear')}</Button> : null}
    </Row>
  )
}
