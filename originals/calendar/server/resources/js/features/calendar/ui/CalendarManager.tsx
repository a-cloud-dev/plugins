import { useReducer } from 'react'
import { RowButton } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { SIGNAL_BG } from '@/ui/theme/signal'
import { HttpFailure } from '@/http/client'
import { useT } from '@/i18n'
import { failureText } from '@/i18n/serverErrors'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { Select } from '@/ui/kit/Select'
import { TextField } from '@/ui/Fields'
import { calendarsApi } from '../data/calendars'
import type { CalendarInfo } from '../engine/model'
import { useEnv } from '../state/env'
import type { CalendarMessageKey } from '../messages'
import { CALENDAR_COLORS, DEFAULT_COLOR, signalFor } from './palette'
import { CheckIcon } from 'lucide-react'

const REFRESH: ReadonlyArray<{ seconds: number; key: CalendarMessageKey }> = [
  { seconds: 3600, key: 'cal.subscribe.every.3600' },
  { seconds: 21_600, key: 'cal.subscribe.every.21600' },
  { seconds: 86_400, key: 'cal.subscribe.every.86400' },
  { seconds: 604_800, key: 'cal.subscribe.every.604800' },
]

export type ManageTarget = { kind: 'create' } | { kind: 'edit'; calendar: CalendarInfo } | { kind: 'delete'; calendar: CalendarInfo }

type State = { name: string; color: string; url: string; refresh: number; subscribe: boolean; error: string | null; busy: boolean }
const merge = (state: State, change: Partial<State>): State => ({ ...state, ...change })

export function CalendarManager({ target, onClose }: { target: ManageTarget; onClose: () => void }) {
  const env = useEnv()
  const { store, t } = env
  const product = useT()
  const own = target.kind === 'create' ? null : target.calendar
  const [state, patch] = useReducer(merge, { name: own?.name ?? '', color: own?.color ?? DEFAULT_COLOR, url: '', refresh: own?.subscription?.refreshSeconds ?? 21_600, subscribe: false, error: null, busy: false })
  const refresh = () => calendarsApi.list().then((calendars) => store.setCalendars(calendars))
  const done = () => refresh().then(() => (state.subscribe ? env.reloadEvents() : undefined)).then(onClose)
  const fail = (cause: unknown) => patch({ busy: false, error: cause instanceof HttpFailure ? (cause.status === 422 && cause.field === 'url' ? t('cal.subscribe.refused') : failureText(product, cause)) : t('cal.toast.failed') })
  const save = () => {
    patch({ busy: true, error: null })
    const name = state.name.trim()
    const request =
      target.kind === 'edit'
        ? calendarsApi.update(target.calendar.id, { name, color: state.color, ...(target.calendar.subscription ? { refreshSeconds: state.refresh } : {}) })
        : state.subscribe
          ? calendarsApi.subscribe({ name, color: state.color, url: state.url.trim(), refreshSeconds: state.refresh })
          : calendarsApi.create({ name, color: state.color, timeZone: null })
    request.then(done, fail)
  }
  if (target.kind === 'delete') {
    return (
      <Dialog
        open
        onOpenChange={(open) => (open ? undefined : onClose())}
        title={t('cal.manage.deleteTitle', { name: target.calendar.name })}
        description={t('cal.manage.deleteBody')}
        actions={
          <>
            <Button onClick={onClose}>{t('cal.cancel')}</Button>
            <Button variant="danger" disabled={state.busy} onClick={() => calendarsApi.remove(target.calendar.id).then(done, fail)}>
              {t('cal.delete')}
            </Button>
          </>
        }
      >
        {state.error ? <p role="alert" className="text-sm text-destructive">{state.error}</p> : null}
      </Dialog>
    )
  }
  return (
    <Dialog
      open
      onOpenChange={(open) => (open ? undefined : onClose())}
      title={target.kind === 'create' ? (state.subscribe ? t('cal.subscribe.title') : t('cal.manage.create')) : t('cal.manage.edit')}
      width={420}
      actions={
        <>
          <Button onClick={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" disabled={state.busy || state.name.trim() === '' || (state.subscribe && state.url.trim() === '')} onClick={save}>
            {t('cal.save')}
          </Button>
        </>
      }
    >
      <div className="grid gap-4 pt-1">
        {target.kind === 'create' ? (
          <SegmentedControl
            label={t('cal.manage.kind')}
            value={state.subscribe ? 'subscribe' : 'create'}
            items={[
              { id: 'create', label: t('cal.manage.new') },
              { id: 'subscribe', label: t('cal.subscribe.tab') },
            ]}
            onChange={(id) => patch({ subscribe: id === 'subscribe', error: null })}
          />
        ) : null}
        <TextField label={t('cal.manage.name')} value={state.name} onChange={(event) => patch({ name: event.target.value })} autoFocus error={state.subscribe ? null : state.error} />
        {state.subscribe || own?.subscription ? (
          <Select
            field
            label={t('cal.subscribe.refresh.label')}
            value={String(state.refresh)}
            width={200}
            options={REFRESH.map((option) => ({ value: String(option.seconds), label: t(option.key) }))}
            onChange={(value) => patch({ refresh: Number(value) })}
          />
        ) : null}
        {state.subscribe ? <TextField label={t('cal.subscribe.url')} type="url" inputMode="url" value={state.url} onChange={(event) => patch({ url: event.target.value })} helper={t('cal.subscribe.help')} error={state.error} /> : null}
        <div role="radiogroup" aria-label={t('cal.manage.color')} className="flex flex-wrap gap-2">
          {CALENDAR_COLORS.map((color) => (
            <RowButton
              key={color.signal}
              role="radio"
              aria-checked={signalFor(state.color) === color.signal}
              aria-label={color.signal}
              onClick={() => patch({ color: color.hex })}
              className={cn('size-8 min-h-0 w-8 justify-center p-0', signalFor(state.color) === color.signal && 'ring-2 ring-primary')}
            >
              <span className={cn('flex size-6 items-center justify-center rounded-sm text-white', SIGNAL_BG[color.signal])}>{signalFor(state.color) === color.signal ? <CheckIcon className="size-4" strokeWidth={3} /> : null}</span>
            </RowButton>
          ))}
        </div>
      </div>
    </Dialog>
  )
}
