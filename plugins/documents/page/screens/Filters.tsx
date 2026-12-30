import { DateField, Dialog, IconButton, Menu, Popover, Row, Select, Stack, TextField, useFormat, useNarrow, useState, useT } from '@a-cloud/ui'
import { post, type Named, type Order, type Shelf } from '../generated.ts'
import { OwnTrial, type Trial } from './OwnInput.tsx'
import { useOwn } from './own.ts'
import { useKinds } from './said.ts'
import { indented, treeOf } from './tags.ts'
import type { Browsing } from './useShelf.ts'
import { isNarrowed, NOTHING, usedIn } from './wanted.ts'

const ORDERS: Order[] = ['newest', 'oldest', 'name', 'added']

const MANY = 12

const LOOKS = [
  { id: 'rows', icon: 'list' },
  { id: 'table', icon: 'table' },
  { id: 'tiles', icon: 'board' },
] as const

type Given = { label: string; value: number | null; options: Pick<Named, 'id' | 'name'>[]; onChange: (value: number | null) => void }
type Shown = { shelf: Shelf; browsing: Browsing }

function One({ label, value, options, onChange }: Given) {
  const { fill } = useFormat()
  if (options.length === 0 && value === null) return null
  const all = { value: '', label: fill('every', { name: label }) }
  return <Select label={label} compact search={options.length > MANY} value={value === null ? '' : String(value)} onChange={(next) => onChange(next === '' ? null : Number(next))} options={[all, ...options.map(({ id, name }) => ({ value: String(id), label: name }))]} />
}

function KeepView({ shelf, browsing }: Shown) {
  const t = useT()
  const [name, setName] = useState<string | null>(null)
  const keep = async () => {
    if (await browsing.act.run('post', post('/views'), { name: name ?? '', wanted: shelf.wanted }, { done: 'view.kept' })) setName(null)
  }
  return (
    <>
      <IconButton icon="bookmark" label={t('view.keep')} onPress={() => setName('')} />
      <Dialog title={t('view.keep')} open={name !== null} onClose={() => setName(null)} confirm={{ label: t('save'), disabled: !name?.trim() }} onConfirm={() => void keep()}>
        <TextField label={t('view.name')} value={name ?? ''} onChange={setName} autoFocus />
      </Dialog>
    </>
  )
}

function Days({ shelf, browsing }: Shown) {
  const t = useT()
  const { from, to } = shelf.wanted
  return (
    <>
      <DateField label={t('from')} value={from ?? ''} onChange={(next) => browsing.narrow({ from: next || null })} />
      <DateField label={t('to')} value={to ?? ''} onChange={(next) => browsing.narrow({ to: next || null })} />
    </>
  )
}

function Choices({ shelf, browsing }: Shown) {
  const t = useT()
  const { wanted, senders, kinds, tags, folders } = shelf
  const { narrow } = browsing
  const { offered } = useKinds()
  const all = offered(kinds)
  const chosen = wanted.class ? all.find(({ code }) => code === wanted.class)?.id : wanted.kind
  const pick = (id: number | null) => {
    const code = all.find((kind) => kind.id === id)?.code ?? null
    narrow({ class: code, kind: code ? null : id })
  }
  return (
    <>
      <One label={t('sender')} value={wanted.sender} options={senders} onChange={(sender) => narrow({ sender })} />
      <One label={t('kind')} value={chosen ?? null} options={all} onChange={pick} />
      <One label={t('tag')} value={wanted.tag} options={treeOf(tags).map((branch) => ({ id: branch.tag.id, name: indented(branch) }))} onChange={(tag) => narrow({ tag })} />
      {folders.length > 1 ? <One label={t('folder')} value={wanted.place} options={folders} onChange={(place) => narrow({ place })} /> : null}
    </>
  )
}

function Own({ shelf, browsing }: Shown) {
  const t = useT()
  const { read, typed } = useOwn()
  const { wanted, fields } = shelf
  const field = fields.find(({ id }) => id === wanted.field)
  const value: Trial = { field: wanted.field, holds: wanted.holds ?? '', least: typed(field, wanted.least ?? ''), most: typed(field, wanted.most ?? '') }
  const change = (next: Trial) => {
    const least = read(field, next.least)
    const most = read(field, next.most)
    if (least === null || most === null) return browsing.act.say(t('own.wrong'))
    browsing.narrow({ field: next.field, holds: next.holds || null, least: least || null, most: most || null })
  }
  return <OwnTrial key={`${wanted.field}`} fields={fields} value={value} onChange={change} />
}

function Sorting({ shelf, browsing }: Shown) {
  const t = useT()
  return <Select label={t('order')} compact value={shelf.wanted.order ?? (shelf.wanted.show === 'open' ? 'added' : 'newest')} onChange={(order) => browsing.narrow({ order: ORDERS.find((one) => one === order) ?? null })} options={ORDERS.map((value) => ({ value, label: t(`order.${value}`) }))} />
}

export function Filters({ shelf, browsing, look, onLook }: Shown & { look?: string; onLook?: (look: string) => void }) {
  const t = useT()
  const { fill, when } = useFormat()
  const isNarrow = useNarrow()
  const { wanted } = shelf
  const { show } = browsing
  const isInbox = wanted.show === 'open'
  const used = usedIn(wanted) - (isInbox ? 1 : 0)
  const day = (value: string | null) => (value ? when(value, 'date') : '…')
  const isShort = isNarrow || browsing.open !== null
  const period = wanted.from || wanted.to ? `${day(wanted.from)} – ${day(wanted.to)}` : t('period')
  const hasOwn = shelf.fields.some(({ sort }) => sort !== 'link')
  const own = shelf.fields.find(({ id }) => id === wanted.field)?.name
  return (
    <Row gap={2}>
      {isShort ? (
        <Popover label={used > 0 ? fill('filter.used', { count: String(used) }) : t('filter')}>
          <Stack gap={3}>
            <Choices shelf={shelf} browsing={browsing} />
            <Days shelf={shelf} browsing={browsing} />
            {hasOwn ? <Own shelf={shelf} browsing={browsing} /> : null}
            <Sorting shelf={shelf} browsing={browsing} />
          </Stack>
        </Popover>
      ) : (
        <>
          <Choices shelf={shelf} browsing={browsing} />
          <Popover label={period}><Stack gap={3}><Days shelf={shelf} browsing={browsing} /></Stack></Popover>
          {hasOwn ? <Popover label={own ?? t('own')}><Own shelf={shelf} browsing={browsing} /></Popover> : null}
          <Sorting shelf={shelf} browsing={browsing} />
        </>
      )}
      {onLook ? <Menu label={t('look')} icon={LOOKS.find(({ id }) => id === look)?.icon ?? 'list'} items={LOOKS.map(({ id, icon }) => ({ id, icon, label: t(id) }))} onChoose={onLook} /> : null}
      {wanted.one === null && isNarrowed(wanted) && (!isInbox || used > 0) ? <KeepView shelf={shelf} browsing={browsing} /> : null}
      {used > 0 ? <IconButton icon="close" label={t('clear')} onPress={() => show({ ...NOTHING, show: isInbox ? 'open' : null, words: wanted.words, order: wanted.order })} /> : null}
    </Row>
  )
}
