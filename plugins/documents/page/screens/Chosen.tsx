import type { ComponentProps } from 'react'
import { Dialog, IconButton, SelectionBar, TextField, useState, useT } from '@a-cloud/ui'
import { post, type Shelf } from '../generated.ts'
import { FilingList } from './Filing.tsx'
import type { Queue } from './useQueue.ts'
import type { Browsing } from './useShelf.ts'

type What = 'sender' | 'kind' | 'tag'

const WAYS = [
  { what: 'tag', icon: 'tag', label: 'tag.add' },
  { what: 'sender', icon: 'people', label: 'set.sender' },
  { what: 'kind', icon: 'note', label: 'set.kind' },
] as const

export function Chosen({ shelf, browsing, queue, resting }: { shelf: Shelf; browsing: Browsing; queue: Queue; resting: ComponentProps<typeof SelectionBar>['resting'] }) {
  const t = useT()
  const { act, chosen, setChosen } = browsing
  const [asking, setAsking] = useState<What | null>(null)
  const [name, setName] = useState('')
  const [isFiling, setFiling] = useState(false)
  const label = WAYS.find(({ what }) => what === asking)?.label
  const set = async () => {
    const ids = chosen.map(Number)
    const done = asking === 'tag' ? act.run('post', post('/tags'), { ids, tag: name, on: true }) : act.run('post', post('/fields'), { ids, fields: { [String(asking)]: name } })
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
        {shelf.filing ? <IconButton icon="archive" label={t('filing.proposal')} onPress={() => setFiling(true)} /> : null}
      </SelectionBar>
      {isFiling && shelf.filing ? <FilingList rows={shelf.rows.filter(({ id }) => chosen.includes(String(id)))} base={shelf.filing.name} onClose={() => setFiling(false)} /> : null}
      <Dialog title={label ? t(label) : ''} open={asking !== null} onClose={() => setAsking(null)} confirm={{ label: t('save'), disabled: !name.trim() }} onConfirm={() => void set()}>
        <TextField label={t('set.name')} value={name} onChange={setName} autoFocus />
      </Dialog>
    </>
  )
}
