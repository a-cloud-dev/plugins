import { Button, IconButton, Menu, Properties, Property, RichText, Row, Select, Stack, StatusChip, Text } from '@a-cloud/ui'
import type { CalendarInfo, Link, Proposed, Said } from '@/app/engine/model'
import { isOff, type Occurrence } from '@/app/engine/occurrence'
import { MS_DAY, zoneTable } from '@/app/engine/time'
import { useEnv, type CalendarEnv } from '@/app/state/env'
import { mayChange } from '@/app/state/forward'
import { reminderText } from '@/app/state/reminders'
import { ruleText } from '@/app/state/repeatText'
import { htmlOfPlain, richOf } from '@/app/text/rich'
import { canOpen, fileKey, filesOf, piecesOf } from '@/app/ui/links'
import { meetingOf } from '@/app/ui/meeting'
import type { Signal } from '@/ui/theme/signal'
import { Answers } from './Answers.tsx'
import { choose, menuOf, type MenuActions } from './cardMenu.ts'
import { coloursOf, hexOf, OWN_COLOUR, shownColour } from './colours.ts'
import { Guests } from './Guests.tsx'
import type { Meeting } from './meetings.ts'
import { docOf } from './rich.ts'

export type CardActions = MenuActions & {
  color: (color: string | null) => void
  answer: (said: Said) => void
  accept: (proposed: Proposed) => void
  file: (link: Link) => void
  close: () => void
}

type Props = { meeting: Meeting; calendars: readonly CalendarInfo[]; signals: ReadonlyMap<string, Signal>; actions: CardActions }

function elsewhere({ zone, startMs, endMs, allDay, fields }: Occurrence, { t, fmt }: CalendarEnv): string | null {
  const endZone = fields.endTimeZone ?? zone
  if (allDay || zone === null || endZone === null || (fmt.timeIn(startMs, zone) === fmt.time(startMs) && fmt.timeIn(endMs, endZone) === fmt.time(endMs))) return null
  const named = (place: string) => place.replaceAll('_', ' ')
  if (endZone === zone) return t('cal.ft.timeIn', { time: `${fmt.timeIn(startMs, zone)} – ${fmt.timeIn(endMs, zone)}`, zone: named(zone) })
  const said = (ms: number, place: string) => t('cal.ft.timeIn', { time: `${fmt.weekdayShort(Math.floor(zoneTable(place).instantToLocal(ms) / MS_DAY))} ${fmt.timeIn(ms, place)}`, zone: named(place) })
  return `${said(startMs, zone)} – ${said(endMs, endZone)}`
}

function Places({ fields, onFile }: Pick<Occurrence, 'fields'> & { onFile: (link: Link) => void }) {
  const { t } = useEnv()
  const links = Object.values(fields.links).filter(({ href }) => fileKey(href) === null && canOpen(href))
  const files = filesOf(Object.values(fields.links))
  return (
    <>
      {fields.location ? <Property label={t('cal.location')} {...(canOpen(fields.location) ? { to: fields.location } : {})}><Text>{fields.location}</Text></Property> : null}
      {files.length > 0 ? <Property label={t('cal.files')}><Stack gap={1}>{files.map((link) => <Button key={link.href} variant="text" onPress={() => onFile(link)}>{link.title || t('cal.files')}</Button>)}</Stack></Property> : null}
      {links.length > 0 ? <Property label={t('cal.links')}><Stack gap={1}>{links.map((link) => <Button key={link.href} variant="text" to={link.href}>{link.title || link.href}</Button>)}</Stack></Property> : null}
    </>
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
  return (
    <Properties>
      <Places fields={fields} onFile={actions.file} />
      {fields.alerts.length > 0 ? <Property label={t('cal.notification')}><Text>{fields.alerts.map(({ minutesBefore }) => reminderText(minutesBefore, occurrence.allDay, env)).join(', ')}</Text></Property> : null}
      {fields.freeBusyStatus === 'free' ? <Property label={t('cal.status')}><Text>{t('cal.free')}</Text></Property> : null}
      {fields.privacy === 'public' ? null : <Property label={t('cal.visibility')}><Text>{t(`cal.visibility.${fields.privacy}`)}</Text></Property>}
      <Property label={t('cal.calendar')}><Row gap={1} wrap>{homes.map(({ id, name }) => <StatusChip key={id} label={name.slice(0, 100)} signal={signals.get(id) ?? 'blue'} />)}</Row></Property>
      {canEdit && !occurrence.isInvitation ? (
        <Property label={t('cal.color')}>
          <Select compact label={t('cal.color')} value={occurrence.color === null ? OWN_COLOUR : shownColour(occurrence.color)} options={coloursOf(home, t)} onChange={(chosen) => actions.color(hexOf(chosen))} />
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
  const guests = Object.values(fields.participants)
  return (
    <Stack gap={2}>
      <Row align="between" gap={2}>
        <Text size="large" struck={isOff(occurrence)}>{(occurrence.title || t('cal.noTitle')).slice(0, 500)}</Text>
        <Row gap={0}>
          {canEdit && mayChange(occurrence) ? <IconButton icon="edit" label={t('cal.edit')} onPress={actions.edit} /> : null}
          {canEdit ? <IconButton icon="trash" label={t('cal.delete')} onPress={actions.remove} /> : null}
          {items.length > 0 ? <Menu icon="more" label={t('cal.more')} items={items} onChoose={(id) => choose(id, actions)} /> : null}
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
      {fields.description ? <Description fields={fields} /> : null}
      {guests.length > 0 ? <Guests occurrence={occurrence} onAccept={canEdit && mayChange(occurrence) ? actions.accept : null} /> : null}
      <Details {...props} />
      {isCalledOff && canEdit ? <Row align="end"><Button onPress={actions.remove}>{t('cal.cancelled.remove')}</Button></Row> : null}
      {occurrence.myStatus !== null && occurrence.isInvitation && !isCalledOff ? <Answers key={occurrence.id} occurrence={occurrence} onAnswer={actions.answer} /> : null}
    </Stack>
  )
}
