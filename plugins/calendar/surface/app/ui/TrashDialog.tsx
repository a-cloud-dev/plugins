import { useEffect, useState } from 'react'
import { Trash2Icon, UndoIcon } from 'lucide-react'
import type { Thrown } from '@/host/api'
import { Button, IconButton } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { Dot } from '@/ui/kit/Dot'
import { trashApi } from '../data/trash'
import { nearest } from '../engine/nearest'
import { dayNumberOf, zoneTable } from '../engine/time'
import { useEnv } from '../state/env'
import { dueWords } from '../state/taskWords'
import { signalFor } from './palette'

type Listed = { thrown: Thrown[]; next: number | null }
type State = Listed | 'loading' | 'failed'
type Aim = Thrown | 'all'

const titleOf = ({ event, task }: Thrown): string => (event ?? task)?.title ?? ''

const EMPTY: Listed = { thrown: [], next: null }

function Entry({ one, onRestore, onDrop }: { one: Thrown; onRestore: () => void; onDrop: () => void }) {
  const env = useEnv()
  const { t, fmt, store, displayZone, myAddresses } = env
  const { event, task } = one
  const calendar = store.getState().calendars.find((candidate) => candidate.id === (event ?? task)?.calendarId)
  const at = Date.parse(one.at)
  const stood = event ? nearest(event, at, { displayZone, myAddresses }) : null
  const when = stood === null ? null : stood.allDay ? fmt.dayLong(stood.startDay) : `${fmt.dayLong(stood.startDay)}, ${fmt.time(stood.startMs)}`
  const title = titleOf(one) || t('cal.noTitle')
  const about = task ? [t('cal.tasks.name'), task.due ? dueWords(task.due, env) : ''] : [when, event?.location]
  return (
    <li className="flex items-center gap-3 border-b border-border py-2 last:border-0">
      <Dot signal={signalFor(event?.color ?? calendar?.color ?? '')} />
      <span className="min-w-0 flex-1">
        <span className="block truncate text-sm font-medium">{title}</span>
        <span className="block truncate text-xs text-muted-foreground">{about.filter(Boolean).join(' · ')}</span>
        <span className="block truncate text-xs text-muted-foreground">{t('cal.trash.at', { when: fmt.dayMedium(dayNumberOf(zoneTable(displayZone).instantToLocal(at))) })}</span>
      </span>
      <IconButton icon={UndoIcon} label={t('cal.trash.restore', { title })} onClick={onRestore} />
      <IconButton icon={Trash2Icon} label={t('cal.trash.drop', { title })} onClick={onDrop} />
    </li>
  )
}

function Sure({ aim, onDrop, onClose }: { aim: Aim; onDrop: () => void; onClose: () => void }) {
  const { t } = useEnv()
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={aim === 'all' ? t('cal.trash.empty') : t('cal.trash.drop', { title: titleOf(aim) || t('cal.noTitle') })}
      description={t('cal.trash.sure')}
      width={420}
      actions={
        <>
          <Button onClick={onClose}>{t('cal.cancel')}</Button>
          <Button variant="danger" onClick={onDrop}>{t('cal.delete')}</Button>
        </>
      }
    />
  )
}

function useTrash() {
  const { t, store, tasks } = useEnv()
  const [state, setState] = useState<State>('loading')
  const without = (gone: Aim) => setState((known) => (typeof known === 'string' ? known : gone === 'all' ? EMPTY : { ...known, thrown: known.thrown.filter((one) => one.id !== gone.id) }))
  const load = () => {
    setState('loading')
    trashApi.page(null).then(setState, () => setState('failed'))
  }
  const more = (known: Listed) => trashApi.page(known.next).then((page) => setState({ thrown: [...known.thrown, ...page.thrown], next: page.next }), () => notifyError(t('cal.load.failed')))
  const restore = (one: Thrown) => {
    without(one)
    const { event } = one
    if (event) store.commit('restored', [{ id: event.id, before: null, after: event }], { kind: 'restore', event, from: one.id })
    else trashApi.restore(one.id).then(tasks.load).then(() => notify(t('cal.tasks.restored')), () => notifyError(t('cal.toast.failed')))
  }
  const drop = (aim: Aim) => {
    trashApi.drop(aim === 'all' ? null : aim.id).then(() => without(aim), () => notifyError(t('cal.toast.failed')))
  }
  useEffect(load, [])
  return { state, load, more, restore, drop }
}

export function TrashDialog({ onClose }: { onClose: () => void }) {
  const { t } = useEnv()
  const { state, load, more, restore, drop } = useTrash()
  const [aim, setAim] = useState<Aim | null>(null)
  if (aim !== null) {
    const sure = () => {
      drop(aim)
      setAim(null)
    }
    return <Sure aim={aim} onDrop={sure} onClose={() => setAim(null)} />
  }
  const listed = typeof state === 'string' ? EMPTY : state
  const hasSome = listed.thrown.length > 0
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t('cal.trash')}
      description={t('cal.trash.hint')}
      secondary={hasSome ? <Button onClick={() => setAim('all')}>{t('cal.trash.empty')}</Button> : undefined}
      actions={<Button variant="filled" onClick={onClose}>{t('cal.close')}</Button>}
    >
      {state === 'loading' ? <p role="status" className="text-sm text-muted-foreground">{t('cal.loading')}</p> : null}
      {state === 'failed' ? (
        <div role="alert" className="flex items-center justify-between gap-2 text-sm">
          {t('cal.load.failed')}
          <Button onClick={load}>{t('cal.load.retry')}</Button>
        </div>
      ) : null}
      {typeof state !== 'string' && !hasSome ? <p role="status" className="text-sm text-muted-foreground">{t('cal.trash.none')}</p> : null}
      <ul>
        {listed.thrown.map((one) => (
          <Entry key={one.id} one={one} onRestore={() => restore(one)} onDrop={() => setAim(one)} />
        ))}
      </ul>
      {listed.next === null ? null : <Button onClick={() => void more(listed)}>{t('cal.trash.more')}</Button>}
    </Dialog>
  )
}
