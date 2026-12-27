import { Button, IconButton, Menu, Properties, Property, RichText, Row, Select, Stack, StatusChip, Text, type ComponentProps } from '@a-cloud/ui'
import { isMe } from '@/app/engine/identity'
import type { CalendarInfo, Link, Proposed, Said } from '@/app/engine/model'
import { isOff, type Occurrence } from '@/app/engine/occurrence'
import { MS_DAY, zoneTable } from '@/app/engine/time'
import { homeFor } from '@/app/state/editorDraft'
import { useEnv, type CalendarEnv } from '@/app/state/env'
import { canPassOn, canWrite, mayChange } from '@/app/state/forward'
import { canPropose } from '@/app/state/proposal'
import { reminderText } from '@/app/state/reminders'
import { ruleText } from '@/app/state/repeatText'
import { htmlOfPlain, richOf } from '@/app/text/rich'
import { allReachable, canOpen, fileKey, filesOf, piecesOf } from '@/app/ui/links'
import { meetingOf } from '@/app/ui/meeting'
import { CALENDAR_COLORS, signalFor } from '@/app/ui/palette'
import type { Signal } from '@/ui/theme/signal'
import { Answers } from './Answers.tsx'
import { Guests } from './Guests.tsx'
import type { Meeting } from './meetings.ts'
import { docOf } from './rich.ts'

export type CardActions = {
  edit: () => void
  remove: () => void
  duplicate: (calendarId: string) => void
  color: (color: string | null) => void
  more: () => void
  answer: (said: Said) => void
  accept: (proposed: Proposed) => void
  file: (link: Link) => void
  close: () => void
}

type Props = { meeting: Meeting; calendars: readonly CalendarInfo[]; signals: ReadonlyMap<string, Signal>; actions: CardActions }
type Items = ComponentProps<'Menu'>['items']

const OWN_COLOUR = 'calendar'

function elsewhere({ zone, startMs, endMs, allDay, fields }: Occurrence, { t, fmt }: CalendarEnv): string | null {
  const endZone = fields.endTimeZone ?? zone
  if (allDay || zone === null || endZone === null || (fmt.timeIn(startMs, zone) === fmt.time(startMs) && fmt.timeIn(endMs, endZone) === fmt.time(endMs))) return null
  const named = (place: string) => place.replaceAll('_', ' ')
  if (endZone === zone) return t('cal.ft.timeIn', { time: `${fmt.timeIn(startMs, zone)} – ${fmt.timeIn(endMs, zone)}`, zone: named(zone) })
  const said = (ms: number, place: string) => t('cal.ft.timeIn', { time: `${fmt.weekdayShort(Math.floor(zoneTable(place).instantToLocal(ms) / MS_DAY))} ${fmt.timeIn(ms, place)}`, zone: named(place) })
  return `${said(startMs, zone)} – ${said(endMs, endZone)}`
}

function menuOf(occurrence: Occurrence, calendars: readonly CalendarInfo[], { t, myAddresses }: CalendarEnv): Items {
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const home = homeFor(calendars, occurrence.calendarId)
  const addresses = Object.values(occurrence.fields.participants).map(({ email }) => email).filter((email) => email !== '' && !isMe(myAddresses, email))
  return [
    ...(canPassOn(occurrence, calendars) ? [{ id: 'more:forward', label: t('cal.forward'), icon: 'forward' as const }] : []),
    ...(canWrite(occurrence, calendars, myAddresses) ? [{ id: 'more:write', label: t('cal.guests.write'), icon: 'comment' as const }] : []),
    ...(occurrence.myStatus !== null && canPropose(occurrence) ? [{ id: 'more:propose', label: t('cal.propose'), icon: 'clock' as const }] : []),
    ...(home ? [{ id: `copy:${home}`, label: t('cal.duplicate'), icon: 'copy' as const }] : []),
    ...(allReachable(addresses) ? [{ id: 'addresses', label: t('cal.guests.copy'), icon: 'copy' as const, copy: addresses.join(', ').slice(0, 2000) }] : []),
    ...writable.filter(({ id }) => id !== home).map((calendar, at) => ({ id: `copy:${calendar.id}`, label: `${t('cal.copyTo')}: ${calendar.name}`, separator: at === 0 })),
  ].slice(0, 50)
}

function Places({ fields, onFile }: Pick<Occurrence, 'fields'> & { onFile: (link: Link) => void }) {
  const { t } = useEnv()
  const links = Object.values(fields.links).filter(({ href }) => fileKey(href) === null && canOpen(href))
  const files = filesOf(Object.values(fields.links))
  if (!fields.location && files.length + links.length === 0) return null
  return (
    <Properties>
      {fields.location ? <Property label={t('cal.location')} {...(canOpen(fields.location) ? { to: fields.location } : {})}><Text>{fields.location}</Text></Property> : null}
      {files.length > 0 ? <Property label={t('cal.files')}><Stack gap={1}>{files.map((link) => <Button key={link.href} variant="text" onPress={() => onFile(link)}>{link.title || t('cal.files')}</Button>)}</Stack></Property> : null}
      {links.length > 0 ? <Property label={t('cal.links')}><Stack gap={1}>{links.map((link) => <Button key={link.href} variant="text" to={link.href}>{link.title || link.href}</Button>)}</Stack></Property> : null}
    </Properties>
  )
}

function Details({ meeting, calendars, signals, actions }: Props) {
  const env = useEnv()
  const { t } = env
  const occurrence = meeting.main
  const { fields } = occurrence
  const homes = [meeting.main, ...meeting.others].flatMap(({ calendarId }) => calendars.find(({ id }) => id === calendarId) ?? [])
  const canEdit = homes[0]?.rights.mayWriteAll === true
  const home = signals.get(occurrence.calendarId) ?? 'blue'
  const colours = [{ value: OWN_COLOUR, label: t('cal.color.default'), signal: home }, ...CALENDAR_COLORS.map(({ signal }) => ({ value: signal, label: t(`cal.color.${signal}`), signal }))]
  return (
    <Properties>
      {fields.alerts.length > 0 ? <Property label={t('cal.notification')}><Text>{fields.alerts.map(({ minutesBefore }) => reminderText(minutesBefore, occurrence.allDay, env)).join(', ')}</Text></Property> : null}
      {fields.freeBusyStatus === 'free' ? <Property label={t('cal.status')}><Text>{t('cal.free')}</Text></Property> : null}
      {fields.privacy === 'public' ? null : <Property label={t('cal.visibility')}><Text>{t(`cal.visibility.${fields.privacy}`)}</Text></Property>}
      <Property label={t('cal.calendar')}><Row gap={1} wrap>{homes.map(({ id, name }) => <StatusChip key={id} label={name.slice(0, 100)} signal={signals.get(id) ?? 'blue'} />)}</Row></Property>
      {canEdit && !occurrence.isInvitation ? (
        <Property label={t('cal.color')}>
          <Select compact label={t('cal.color')} value={occurrence.color === null ? OWN_COLOUR : signalFor(occurrence.color)} options={colours} onChange={(chosen) => actions.color(CALENDAR_COLORS.find(({ signal }) => signal === chosen)?.hex ?? null)} />
        </Property>
      ) : null}
    </Properties>
  )
}

function Description({ fields }: Pick<Occurrence, 'fields'>) {
  const { t } = useEnv()
  const rich = richOf(fields)
  const isPlain = rich === null && !piecesOf(fields.description).some((piece) => piece.isLink)
  return isPlain ? <Stack gap={0}>{fields.description.split('\n').map((line, at) => <Text key={at}>{line || '\u00a0'}</Text>)}</Stack> : <RichText label={t('cal.description')} readOnly value={docOf(rich ?? htmlOfPlain(fields.description))} />
}

export function EventCard(props: Props) {
  const env = useEnv()
  const { t, fmt, locale } = env
  const { meeting, calendars, actions } = props
  const occurrence = meeting.main
  const { fields, source } = occurrence
  const canEdit = calendars.find(({ id }) => id === occurrence.calendarId)?.rights.mayWriteAll === true
  const isCalledOff = occurrence.isInvitation && occurrence.status === 'cancelled'
  const address = fields.status === 'cancelled' ? null : meetingOf(fields)
  const rule = source.recurrenceRules[0]
  const away = elsewhere(occurrence, env)
  const items = menuOf(occurrence, calendars, env)
  const choose = (id: string) => (id.startsWith('copy:') ? actions.duplicate(id.slice(5)) : id.startsWith('more:') ? actions.more() : undefined)
  const guests = Object.values(fields.participants)
  return (
    <Stack gap={3}>
      <Row align="between" gap={2}>
        <Text size="large" struck={isOff(occurrence)}>{(occurrence.title || t('cal.noTitle')).slice(0, 500)}</Text>
        <Row gap={0}>
          {canEdit && mayChange(occurrence) ? <IconButton icon="edit" label={t('cal.edit')} onPress={actions.edit} /> : null}
          {canEdit ? <IconButton icon="trash" label={t('cal.delete')} onPress={actions.remove} /> : null}
          {items.length > 0 ? <Menu icon="more" label={t('cal.more')} items={items} onChoose={choose} /> : null}
          <IconButton icon="close" label={t('cal.close')} onPress={actions.close} />
        </Row>
      </Row>
      <Stack gap={0}>
        <Text>{fmt.dateTimeRange(occurrence.startMs, occurrence.endMs, occurrence.allDay, occurrence.startDay, occurrence.endDay)}</Text>
        {away ? <Text tone="muted" size="small">{away}</Text> : null}
        {rule ? <Text tone="muted" size="small">{ruleText(rule, source.start.slice(0, 10), { t, fmt, locale })}</Text> : null}
        {fields.status === 'cancelled' ? <Text tone="danger">{t('cal.cancelled')}</Text> : null}
      </Stack>
      {address ? <Button variant="filled" to={address}>{t('cal.join')}</Button> : null}
      <Places fields={fields} onFile={actions.file} />
      {fields.description ? <Description fields={fields} /> : null}
      {guests.length > 0 ? <Guests occurrence={occurrence} onAccept={canEdit && mayChange(occurrence) ? actions.accept : null} /> : null}
      <Details {...props} />
      {isCalledOff && canEdit ? <Row align="end"><Button onPress={actions.remove}>{t('cal.cancelled.remove')}</Button></Row> : null}
      {occurrence.myStatus !== null && occurrence.isInvitation && !isCalledOff ? <Answers key={occurrence.id} occurrence={occurrence} onAnswer={actions.answer} /> : null}
    </Stack>
  )
}
