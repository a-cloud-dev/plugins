import type { ComponentProps } from 'react'
import { Dialog, IconButton, Select, SelectionBar, Stack, TextField, useState, useT } from '@a-cloud/ui'
import { post, type Shelf } from '../generated.ts'
import { OwnInput } from './OwnInput.tsx'
import { useOwn } from './own.ts'
import { FilingList } from './Filing.tsx'
import { hasPages } from './said.ts'
import type { Queue } from './useQueue.ts'
import type { Browsing } from './useShelf.ts'

type What = 'sender' | 'kind' | 'tag'

const WAYS = [
  { what: 'tag', icon: 'tag', label: 'tag.add' },
  { what: 'sender', icon: 'people', label: 'set.sender' },
  { what: 'kind', icon: 'note', label: 'set.kind' },
] as const

const MOST_BOUND = 20

function OwnSetting({ shelf, browsing, onClose }: { shelf: Shelf; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { read } = useOwn()
  const fields = shelf.fields.filter(({ sort }) => sort !== 'link')
  const [id, setId] = useState(fields[0]?.id)
  const [value, setValue] = useState('')
  const field = fields.find((one) => one.id === id)
  const text = read(field, value)
  const set = async () => {
    if (await browsing.change('/values', browsing.chosen.map(Number), { field: id ?? 0, text: text ?? '' })) onClose()
  }
  const choose = (next: string) => {
    setId(Number(next))
    setValue('')
  }
  return (
    <Dialog title={t('set.own')} open onClose={onClose} confirm={{ label: t('save'), disabled: !text?.trim() }} onConfirm={() => void set()}>
      <Stack gap={3}>
        <Select label={t('own.field')} value={String(id)} options={fields.map((one) => ({ value: String(one.id), label: one.name }))} onChange={choose} />
        {field ? <OwnInput live field={field} label={t('own.is')} value={value} onChange={setValue} /> : null}
      </Stack>
    </Dialog>
  )
}

export function Chosen({ shelf, browsing, queue, resting }: { shelf: Shelf; browsing: Browsing; queue: Queue; resting: ComponentProps<typeof SelectionBar>['resting'] }) {
  const t = useT()
  const { act, chosen, setChosen } = browsing
  const [asking, setAsking] = useState<What | null>(null)
  const [name, setName] = useState('')
  const [isOwn, setOwn] = useState(false)
  const [isFiling, setFiling] = useState(false)
  const papers = shelf.rows.filter(({ id }) => chosen.includes(String(id)))
  const canBind = papers.length > 0 && papers.length <= MOST_BOUND && papers.length === chosen.length && papers.every(hasPages)
  const label = WAYS.find(({ what }) => what === asking)?.label
  const set = async () => {
    const ids = chosen.map(Number)
    const done = asking === 'tag' ? browsing.change('/tags', ids, { tag: name, on: true }) : browsing.change('/fields', ids, { fields: { [String(asking)]: name } })
    if (await done) setAsking(null)
  }
  const bringBack = async () => {
    if (await act.run('post', post('/aside'), { ids: chosen.map(Number), on: false })) setChosen([])
  }
  const ask = (what: What) => {
    setName('')
    setAsking(what)
  }
  return (
    <>
      <SelectionBar count={chosen.length} total={shelf.rows.length} onAll={() => setChosen(shelf.rows.map(({ id }) => String(id)))} onClear={() => setChosen([])} resting={resting}>
        <IconButton icon="check" label={t('confirm.all')} onPress={() => void queue.confirm(chosen.map(Number))} />
        {shelf.wanted.show === 'open' ? <IconButton icon="clock" label={t('aside')} onPress={() => void queue.setAside(chosen.map(Number))} /> : null}
        {shelf.wanted.show === 'aside' ? <IconButton icon="undo" label={t('aside.back')} onPress={() => void bringBack()} /> : null}
        {WAYS.map(({ what, icon, label }) => (
          <IconButton key={what} icon={icon} label={t(label)} onPress={() => ask(what)} />
        ))}
        {shelf.fields.some(({ sort }) => sort !== 'link') ? <IconButton icon="edit" label={t('set.own')} onPress={() => setOwn(true)} /> : null}
        {shelf.filing ? <IconButton icon="archive" label={t('filing.proposal')} onPress={() => setFiling(true)} /> : null}
        {canBind ? <IconButton icon="page" label={t(papers.length > 1 ? 'bind.join' : 'bind')} onPress={() => browsing.bind(papers.map(({ id }) => id))} /> : null}
      </SelectionBar>
      {isOwn ? <OwnSetting shelf={shelf} browsing={browsing} onClose={() => setOwn(false)} /> : null}
      {isFiling && shelf.filing ? <FilingList rows={papers} base={shelf.filing.name} onClose={() => setFiling(false)} /> : null}
      <Dialog title={label ? t(label) : ''} open={asking !== null} onClose={() => setAsking(null)} confirm={{ label: t('save'), disabled: !name.trim() }} onConfirm={() => void set()}>
        <TextField label={t('set.name')} value={name} onChange={setName} autoFocus />
      </Dialog>
    </>
  )
}
