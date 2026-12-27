import { Button, Callout, Checkbox, Dialog, List, Section, Stack, Text, useEffect, useState } from '@a-cloud/ui'
import type { CalendarWatched } from '@/host/api'
import { calendarsApi } from '@/app/data/calendars'
import type { CalendarInfo } from '@/app/engine/model'
import { useEnv } from '@/app/state/env'
import { remindersFor } from '@/app/state/reminders'
import { Buttons, useRequest } from './CalendarForms.tsx'
import { EditorAlerts } from './EditorAlerts.tsx'

const KINDS = ['added', 'changed', 'removed', 'answered'] as const

export function Reminders({ calendar, onClose }: { calendar: CalendarInfo; onClose: () => void }) {
  const { t, prefs } = useEnv()
  const [timed, setTimed] = useState(() => remindersFor(prefs, calendar.id, false))
  const [allDay, setAllDay] = useState(() => remindersFor(prefs, calendar.id, true))
  const [watched, setWatched] = useState<CalendarWatched | 'loading' | 'failed'>('loading')
  const { isBusy, isFailed, run } = useRequest({ reload: () => Promise.resolve(), onClose })
  const mayWrite = calendar.rights.mayWriteAll
  const load = () => {
    setWatched('loading')
    calendarsApi.watched(calendar.id).then(setWatched, () => setWatched('failed'))
  }
  useEffect(load, [calendar.id])
  const save = () =>
    void run(async () => {
      if (typeof watched !== 'string') await calendarsApi.watch(calendar.id, watched)
      if (mayWrite) await prefs.update({ reminders: { ...prefs.reminders, [calendar.id]: { timed, allDay } } })
    })
  return (
    <Dialog open title={t('cal.reminders.of', { name: calendar.name }).slice(0, 500)} {...(mayWrite ? { description: t('cal.reminders.hint') } : {})} onClose={onClose}>
      <Stack gap={4}>
        {mayWrite ? (
          <>
            <Section title={t('cal.reminders.timed')}><EditorAlerts minutes={timed} allDay={false} onChange={setTimed} /></Section>
            <Section title={t('cal.reminders.allDay')}><EditorAlerts minutes={allDay} allDay onChange={setAllDay} /></Section>
          </>
        ) : null}
        <Section title={t('cal.watched')}>
          {watched === 'loading' ? <List loading label={t('cal.loading')} /> : null}
          {watched === 'failed' ? (
            <Callout tone="danger" title={t('cal.toast.failed')}>
              <Button onPress={load}>{t('cal.load.retry')}</Button>
            </Callout>
          ) : null}
          {typeof watched === 'string' ? null : (
            <Stack gap={1}>
              {KINDS.filter((kind) => calendar.owner === null || kind !== 'answered').map((kind) => <Checkbox key={kind} label={t(`cal.watched.${kind}`)} checked={watched[kind]} onChange={(isOn) => setWatched({ ...watched, [kind]: isOn })} />)}
            </Stack>
          )}
        </Section>
        {isFailed ? <Text tone="danger">{t('cal.toast.failed')}</Text> : null}
        <Buttons label={t('cal.save')} isReady={!isBusy} onPress={save} onClose={onClose} />
      </Stack>
    </Dialog>
  )
}
