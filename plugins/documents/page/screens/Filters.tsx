import { DateField, Dialog, IconButton, Menu, Popover, Row, Select, Stack, TextField, useFormat, useNarrow, useState, useT } from '@a-cloud/ui'
import { post, type Named, type Order, type Shelf } from '../generated.ts'
import { OwnTrial } from './OwnInput.tsx'
import { useOwn } from './own.ts'
import { useKinds } from './said.ts'
import { indented, treeOf } from './tags.ts'
import { NO_TRIAL, trialsOf, trialText, type Trial } from './trials.ts'
import type { Browsing } from './useShelf.ts'
import { isNarrowed, NOTHING, usedIn } from './wanted.ts'

const ORDERS: Order[] = ['newest', 'oldest', 'name', 'added']

const MANY = 12
const MOST_OWN = 5

const LOOKS = [
  { id: 'rows', icon: 'list' },
  { id: 'table', icon: 'table' },
  { id: 'tiles', icon: 'board' },
] as const

type Given = { label: string; none?: string; value: number | null; options: Pick<Named, 'id' | 'name'>[]; onChange: (value: number | null) => void }
type Shown = { shelf: Shelf; browsing: Browsing }

function One({ label, none, value, options, onChange }: Given) {
  const { fill } = useFormat()
  if (options.length === 0 && value === null) return null
  const all = { value: '', label: fill('every', { name: label }) }
  return <Select label={label} compact search={options.length > MANY} value={value === null ? '' : String(value)} onChange={(next) => onChange(next === '' ? null : Number(next))} options={[all, ...(none ? [{ value: '0', label: none }] : []), ...options.map(({ id, name }) => ({ value: String(id), label: name }))]} />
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
      <One label={t('sender')} none={t('without.sender')} value={wanted.sender} options={senders} onChange={(sender) => narrow({ sender })} />
      <One label={t('kind')} none={t('without.kind')} value={chosen ?? null} options={all} onChange={pick} />
      <One label={t('tag')} none={t('without.tag')} value={wanted.tag} options={treeOf(tags).map((branch) => ({ id: branch.tag.id, name: indented(branch) }))} onChange={(tag) => narrow({ tag })} />
      {folders.length > 1 ? <One label={t('folder')} value={wanted.place} options={folders} onChange={(place) => narrow({ place })} /> : null}
    </>
  )
}

function Own({ shelf, browsing }: Shown) {
  const t = useT()
  const { read, typed } = useOwn()
  const { wanted, fields } = shelf
  const trials = trialsOf(wanted.own)
  const shown = trials.length < MOST_OWN ? [...trials, NO_TRIAL] : trials
  const change = (at: number, next: Trial) => {
    const field = fields.find(({ id }) => id === next.field)
    const least = read(field, next.least)
    const most = read(field, next.most)
    if (least === null || most === null) return browsing.act.say(t('own.wrong'))
    browsing.narrow({ own: trialText(shown.map((one, place) => (place === at ? { ...next, least, most } : one))) })
  }
  return (
    <>
      {shown.map((one, at) => {
        const field = fields.find(({ id }) => id === one.field)
        return <OwnTrial key={`${at} ${one.field}`} blank fields={fields} value={{ ...one, least: typed(field, one.least), most: typed(field, one.most) }} onChange={(next) => change(at, next)} />
      })}
    </>
  )
}

function Sorting({ shelf, browsing }: Shown) {
  const t = useT()
  const { order, show } = shelf.wanted
  const usual = show === 'open' ? 'added' : show === 'due' ? 'due' : 'newest'
  const orders: Order[] = shelf.state.due > 0 || show === 'due' || order === 'due' ? [...ORDERS, 'due'] : ORDERS
  return <Select label={t('order')} compact value={order ?? usual} onChange={(next) => browsing.narrow({ order: orders.find((one) => one === next) ?? null })} options={orders.map((value) => ({ value, label: t(`order.${value}`) }))} />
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
  const hasOwn = shelf.fields.length > 0
  const own = trialsOf(wanted.own).flatMap(({ field }) => shelf.fields.filter(({ id }) => id === field)).map(({ name }) => name)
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
          {hasOwn ? <Popover label={own.join(', ') || t('own')}><Stack gap={3}><Own shelf={shelf} browsing={browsing} /></Stack></Popover> : null}
          <Sorting shelf={shelf} browsing={browsing} />
        </>
      )}
      {onLook ? <Menu label={t('look')} icon={LOOKS.find(({ id }) => id === look)?.icon ?? 'list'} items={LOOKS.map(({ id, icon }) => ({ id, icon, label: t(id) }))} onChoose={onLook} /> : null}
      {wanted.one === null && isNarrowed(wanted) && (!isInbox || used > 0) ? <KeepView shelf={shelf} browsing={browsing} /> : null}
      {used > 0 ? <IconButton icon="close" label={t('clear')} onPress={() => show({ ...NOTHING, show: isInbox ? 'open' : null, words: wanted.words, order: wanted.order })} /> : null}
    </Row>
  )
}
