import { Button, Checkbox, DateField, IconButton, Row, Select, Stack, Text, TimeField, useState } from '@a-cloud/ui'
import { dayOfIso, MS_DAY, MS_MINUTE, zoneTable } from '@/engine/time'
import { endAfter, intervalFromDraft, isBackwards, withStart, zonesOf, type EditorDraft } from '@/state/editorDraft'
import { useEnv } from '@/state/env'
import { zoneOptions } from '@/state/zones'

export type EditProps = { draft: EditorDraft; set: (change: Partial<EditorDraft>) => void }

const named = (zone: string) => zone.replaceAll('_', ' ')

function Zones({ draft, set, onClose }: EditProps & { onClose: () => void }) {
  const { t, fmt, locale, displayZone } = useEnv()
  const [hasEnd, setEnd] = useState(draft.endZone !== null)
  const zone = draft.zone ?? displayZone
  const { start, end } = intervalFromDraft(draft)
  const table = zoneTable(zone)
  const from = table.localToInstant(start * MS_MINUTE)
  const to = table.localToInstant(end * MS_MINUTE)
  const options = zoneOptions(from, locale, fmt).map(({ value, text }) => ({ value, label: text }))
  const here = (ms: number) => `${fmt.weekdayShort(Math.floor(zoneTable(displayZone).instantToLocal(ms) / MS_DAY))} ${fmt.time(ms)}`
  const isElsewhere = draft.zone !== null || draft.endZone !== null
  const close = () => {
    set(zonesOf(displayZone, null, displayZone))
    onClose()
  }
  const together = () => {
    setEnd(false)
    set(zonesOf(zone, null, displayZone))
  }
  return (
    <Stack gap={2}>
      <Row gap={1} align="between">
        <Select search label={t('cal.zone')} value={zone} options={options} onChange={(next) => set(zonesOf(next, draft.endZone, displayZone))} />
        <IconButton icon="close" label={t('cal.zone.own')} onPress={close} />
      </Row>
      {hasEnd ? (
        <Row gap={1} align="between">
          <Select search label={t('cal.zone.end')} value={draft.endZone ?? zone} options={options} onChange={(next) => set(zonesOf(zone, next, displayZone))} />
          <IconButton icon="close" label={t('cal.zone.same')} onPress={together} />
        </Row>
      ) : (
        <Row><Button variant="quiet" onPress={() => setEnd(true)}>{t('cal.zone.other')}</Button></Row>
      )}
      {isElsewhere && !isBackwards(draft) ? <Text tone="muted" size="small">{t('cal.zone.here', { time: `${here(from)} – ${here(to)}` })}</Text> : null}
    </Stack>
  )
}

function OneDay({ draft, set }: EditProps) {
  const { t, prefs } = useEnv()
  const { clock } = prefs
  return (
    <Stack gap={2}>
      <DateField label={t('cal.day')} value={draft.startDate} onChange={(date) => date && set(withStart(draft, { startDate: date }))} />
      <Row gap={2}>
        <TimeField clock={clock} label={t('cal.start')} value={draft.startTime} onChange={(time) => time && set(withStart(draft, { startTime: time }))} />
        <TimeField clock={clock} label={t('cal.end')} value={draft.endTime} onChange={(time) => time && set(endAfter(draft, time))} />
      </Row>
    </Stack>
  )
}

function WholeDays({ draft, set }: EditProps) {
  const { t } = useEnv()
  return (
    <Row gap={2}>
      <DateField label={t('cal.start')} value={draft.startDate} onChange={(date) => date && set(withStart(draft, { startDate: date }))} />
      <DateField label={t('cal.end')} value={draft.endDate} min={draft.startDate} onChange={(date) => date && date >= draft.startDate && set({ endDate: date })} />
    </Row>
  )
}

function SeveralDays({ draft, set }: EditProps) {
  const { t, prefs } = useEnv()
  const { startDate, endDate, startTime, endTime, endZone } = draft
  const { clock } = prefs
  return (
    <>
      <Row gap={2}>
        <DateField label={t('cal.start')} value={startDate} onChange={(date) => date && set(withStart(draft, { startDate: date }))} />
        <TimeField clock={clock} label={t('cal.start.time')} value={startTime} onChange={(time) => time && set(withStart(draft, { startTime: time }))} />
      </Row>
      <Row gap={2}>
        <DateField label={t('cal.end')} value={endDate} {...(endZone ? {} : { min: startDate })} onChange={(date) => date && (endZone || date >= startDate) && set({ endDate: date })} />
        <TimeField clock={clock} label={t('cal.end.time')} value={endTime} {...(isBackwards(draft) ? { error: t('cal.backwards') } : {})} onChange={(time) => time && set(endAfter(draft, time))} />
      </Row>
    </>
  )
}

export function EditorWhen({ draft, set }: EditProps) {
  const { t, fmt, displayZone } = useEnv()
  const { allDay, startDate, endDate, zone, endZone } = draft
  const [isZoned, setZoned] = useState(zone !== null || endZone !== null)
  const [isLong, setLong] = useState(false)
  const isSeveral = isLong || startDate !== endDate || endZone !== null
  const Fields = allDay ? WholeDays : isSeveral ? SeveralDays : OneDay
  const days = [...new Set([startDate, endDate])].map((date) => fmt.weekdayLong(dayOfIso(date)))
  return (
    <Stack gap={2}>
      <Fields draft={draft} set={set} />
      <Text tone="muted" size="small">{days.join(' – ')}</Text>
      <Row gap={2} wrap>
        <Checkbox label={t('cal.allDay')} checked={allDay} onChange={(next) => set({ allDay: next })} />
        {allDay || isSeveral ? null : <Button variant="quiet" onPress={() => setLong(true)}>{t('cal.end.otherDay')}</Button>}
      </Row>
      {allDay || isZoned ? null : <Button variant="quiet" onPress={() => setZoned(true)}>{`${t('cal.zone')}: ${named(displayZone)}`}</Button>}
      {isZoned && !allDay ? <Zones draft={draft} set={set} onClose={() => setZoned(false)} /> : null}
    </Stack>
  )
}
