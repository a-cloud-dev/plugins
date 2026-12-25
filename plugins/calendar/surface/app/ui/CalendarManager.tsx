import { useReducer } from 'react'
import { CheckIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { cn } from '@/ui/cn'
import { RowButton } from '@/ui/kit'
import { SIGNAL_BG } from '@/ui/theme/signal'
import { calendarsApi } from '../data/calendars'
import type { CalendarInfo } from '../engine/model'
import { useEnv } from '../state/env'
import { CALENDAR_COLORS, DEFAULT_COLOR, signalFor } from './palette'
import { FeedState } from './FeedState'
import { onEnter } from './keys'

export type ManageTarget = { kind: 'create' } | { kind: 'edit' | 'delete' | 'leave'; calendar: CalendarInfo }

type State = { name: string; color: string; error: string | null; busy: boolean }
const merge = (state: State, change: Partial<State>): State => ({ ...state, ...change })

export function ColorChoice({ value, onChange }: { value: string; onChange: (color: string) => void }) {
  const { t } = useEnv()
  return (
    <div role="radiogroup" aria-label={t('cal.manage.color')} className="flex flex-wrap gap-2">
      {CALENDAR_COLORS.map((color) => {
        const chosen = signalFor(value) === color.signal
        return (
          <RowButton key={color.signal} role="radio" aria-checked={chosen} aria-label={t(`cal.color.${color.signal}`)} onClick={() => onChange(color.hex)} className={cn('size-8 min-h-0 w-8 justify-center p-0', chosen && 'ring-2 ring-primary')}>
            <span className={cn('flex size-6 items-center justify-center rounded-sm text-white', SIGNAL_BG[color.signal])}>{chosen ? <CheckIcon className="size-4" strokeWidth={3} /> : null}</span>
          </RowButton>
        )
      })}
    </div>
  )
}

function useManage(target: ManageTarget, onClose: () => void) {
  const { store, t, reload } = useEnv()
  const own = target.kind === 'create' ? null : target.calendar
  const [state, patch] = useReducer(merge, { name: own?.name ?? '', color: own?.color ?? DEFAULT_COLOR, error: null, busy: false })
  const run = (request: Promise<unknown>) => {
    patch({ busy: true, error: null })
    request
      .then(() => calendarsApi.list())
      .then((calendars) => {
        store.setCalendars(calendars)
        reload()
        onClose()
      })
      .catch(() => patch({ busy: false, error: t('cal.toast.failed') }))
  }
  return { state, patch, run }
}

function Farewell({ target, onClose }: { target: { kind: 'delete' | 'leave'; calendar: CalendarInfo }; onClose: () => void }) {
  const { t } = useEnv()
  const { state, run } = useManage(target, onClose)
  const { calendar, kind } = target
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t(`cal.manage.${kind}Title`, { name: calendar.name })}
      description={t(`cal.manage.${kind}Body`)}
      actions={
        <>
          <Button onClick={onClose}>{t('cal.cancel')}</Button>
          <Button variant="danger" disabled={state.busy} onClick={() => run(kind === 'delete' ? calendarsApi.remove(calendar.id) : calendarsApi.leave(calendar.id))}>
            {t(kind === 'delete' ? 'cal.delete' : 'cal.leave')}
          </Button>
        </>
      }
    >
      {state.error ? <p role="alert" className="text-sm text-destructive">{state.error}</p> : null}
    </Dialog>
  )
}

function Details({ calendar, onClose }: { calendar: CalendarInfo | null; onClose: () => void }) {
  const { t } = useEnv()
  const { state, patch, run } = useManage(calendar ? { kind: 'edit', calendar } : { kind: 'create' }, onClose)
  const ready = !state.busy && state.name.trim() !== ''
  const save = () => {
    const request = { name: state.name.trim(), color: state.color }
    if (ready) run(calendar ? calendarsApi.update(calendar.id, request) : calendarsApi.create(request))
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={t(calendar ? 'cal.manage.edit' : 'cal.manage.create')}
      width={420}
      actions={
        <>
          <Button onClick={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" disabled={!ready} onClick={save}>
            {t('cal.save')}
          </Button>
        </>
      }
    >
      <div className="grid gap-4 pt-1" onKeyDown={onEnter(save)}>
        <TextField label={t('cal.manage.name')} value={state.name} onChange={(event) => patch({ name: event.target.value })} autoFocus error={state.error} />
        <ColorChoice value={state.color} onChange={(color) => patch({ color })} />
        {calendar?.feed ? <FeedState calendar={calendar.id} feed={calendar.feed} /> : null}
      </div>
    </Dialog>
  )
}

export function CalendarManager({ target, onClose }: { target: ManageTarget; onClose: () => void }) {
  if (target.kind === 'delete' || target.kind === 'leave') return <Farewell target={{ kind: target.kind, calendar: target.calendar }} onClose={onClose} />
  return <Details calendar={target.kind === 'edit' ? target.calendar : null} onClose={onClose} />
}
