import { Button, Dialog, Form, Row, Select, Stack, Text, TextField, useState, type ComponentProps } from '@a-cloud/ui'
import { calendarsApi } from '@/app/data/calendars'
import { feedsApi, isTrouble } from '@/app/data/feeds'
import type { CalendarInfo } from '@/app/engine/model'
import { dayNumberOf, zoneTable } from '@/app/engine/time'
import { useEnv } from '@/app/state/env'
import { CALENDAR_COLORS, signalFor } from '@/app/ui/palette'
import { freeColour, hexOf } from './colours.ts'

export type FormProps = { reload: () => Promise<void>; onClose: () => void }

const DAYS = 'days:'
const LONGEST_NAME = 200

export function ColourSelect({ value, onChange }: { value: string; onChange: (hex: string) => void }) {
  const { t } = useEnv()
  return <Select label={t('cal.manage.color')} value={signalFor(value)} options={CALENDAR_COLORS.map(({ signal }) => ({ value: signal, label: t(`cal.color.${signal}`), signal }))} onChange={(chosen) => onChange(hexOf(chosen) ?? value)} />
}

export function useRequest({ reload, onClose }: FormProps) {
  const [state, setState] = useState<'ready' | 'busy' | 'failed'>('ready')
  const run = async (work: () => Promise<unknown>) => {
    if (state === 'busy') return
    setState('busy')
    try {
      await work()
      await reload()
      onClose()
    } catch {
      setState('failed')
    }
  }
  return { isBusy: state === 'busy', isFailed: state === 'failed', run }
}

type Buttons = { label: string; isReady: boolean; variant?: ComponentProps<'Button'>['variant']; onClose: () => void; onPress?: () => void }

export function Buttons({ label, isReady, variant = 'filled', onClose, onPress }: Buttons) {
  const { t } = useEnv()
  return (
    <Row align="end" gap={2}>
      <Button onPress={onClose}>{t('cal.cancel')}</Button>
      {onPress ? <Button variant={variant} disabled={!isReady} onPress={onPress}>{label}</Button> : <Button variant={variant} type="submit" disabled={!isReady}>{label}</Button>}
    </Row>
  )
}

function Feed({ calendar, reload }: { calendar: CalendarInfo; reload: FormProps['reload'] }) {
  const { t, fmt, displayZone } = useEnv()
  const [state, setState] = useState<'ready' | 'reading' | 'failed'>('ready')
  const { feed } = calendar
  if (!feed) return null
  const at = feed.read * 1000
  const day = dayNumberOf(zoneTable(displayZone).instantToLocal(at))
  const read = () => {
    setState('reading')
    feedsApi.read(calendar.id).then(reload).then(() => setState('ready'), () => setState('failed'))
  }
  return (
    <Stack gap={1}>
      <Text tone="muted" size="small">{feed.address.startsWith(DAYS) ? t('cal.sub.days.from') : feed.address}</Text>
      {isTrouble(feed.failed) ? <Text tone="danger">{t(`cal.sub.${feed.failed}`)}</Text> : null}
      {state === 'failed' ? <Text tone="danger">{t('cal.toast.failed')}</Text> : null}
      <Row align="between" gap={2}>
        <Text>{t('cal.sub.read', { when: `${fmt.dayMedium(day)}, ${fmt.time(at)}` })}</Text>
        <Button disabled={state === 'reading'} onPress={read}>{t(state === 'reading' ? 'cal.sub.reading' : 'cal.sub.again')}</Button>
      </Row>
    </Stack>
  )
}

export function Details({ calendar, calendars, reload, onClose }: FormProps & { calendar: CalendarInfo | null; calendars: readonly CalendarInfo[] }) {
  const { t } = useEnv()
  const { isBusy, isFailed, run } = useRequest({ reload, onClose })
  const [name, setName] = useState(calendar?.name ?? '')
  const [color, setColor] = useState(() => calendar?.color ?? freeColour(calendars))
  const isReady = !isBusy && name.trim() !== ''
  const isNamed = calendar?.rights.mayAdmin !== false
  const title = isNamed ? t(calendar ? 'cal.manage.edit' : 'cal.manage.create') : name
  const save = () => {
    const wanted = { name: name.trim(), color }
    if (isReady) void run(() => (calendar ? calendarsApi.update(calendar.id, wanted) : calendarsApi.create(wanted)))
  }
  return (
    <Dialog open title={title.slice(0, 500)} onClose={onClose}>
      <Form label={title.slice(0, 500)} onSubmit={save} {...(isFailed ? { error: t('cal.toast.failed') } : {})}>
        {isNamed ? <TextField autoFocus label={t('cal.manage.name')} value={name} maxLength={LONGEST_NAME} onChange={setName} /> : null}
        <ColourSelect value={color} onChange={setColor} />
        {calendar ? <Feed calendar={calendar} reload={reload} /> : null}
        <Buttons label={t('cal.save')} isReady={isReady} onClose={onClose} />
      </Form>
    </Dialog>
  )
}

export function Farewell({ kind, calendar, reload, onClose }: FormProps & { kind: 'delete' | 'leave'; calendar: CalendarInfo }) {
  const { t } = useEnv()
  const { isBusy, isFailed, run } = useRequest({ reload, onClose })
  const go = () => void run(() => (kind === 'delete' ? calendarsApi.remove(calendar.id) : calendarsApi.leave(calendar.id)))
  return (
    <Dialog open title={t(`cal.manage.${kind}Title`, { name: calendar.name }).slice(0, 500)} description={t(`cal.manage.${kind}Body`)} onClose={onClose}>
      <Stack gap={3}>
        {isFailed ? <Text tone="danger">{t('cal.toast.failed')}</Text> : null}
        <Buttons variant="danger" label={t(kind === 'delete' ? 'cal.delete' : 'cal.leave')} isReady={!isBusy} onPress={go} onClose={onClose} />
      </Stack>
    </Dialog>
  )
}
