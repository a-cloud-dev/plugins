import { Button, List, Properties, Property, Row, Section, Text, useFormat, useNarrow, useT, type Format } from '@a-cloud/ui'
import { ageOn, chatPath, labelName, lines, mailPath, mapPath, phonePath, shownDay, sitePath } from '../shared/people.ts'
import { short } from '../shared/format.ts'
import type { Fields, Labeled } from '../shared/types.ts'
import { waysTo } from '../shared/ways.ts'
import { Linked } from './Linked.tsx'

type Texts = ReturnType<typeof useT>

const kindOf = (t: Texts, label: string): string => (label === '' ? '' : labelName(t, label))

function Values({ base, entries, href }: { base: string; entries: Labeled[]; href: (entry: Labeled) => string | null }) {
  const t = useT()
  return (
    <>
      {entries.map((entry, at) => (
        <Linked key={at} label={t(base)} kind={kindOf(t, entry.label)} value={entry.value} href={href(entry)} />
      ))}
    </>
  )
}

const hasReach = (fields: Fields): boolean => fields.emails.length + fields.phones.length + fields.addresses.length + fields.sites.length + fields.chats.length > 0

const hasMore = (fields: Fields): boolean => fields.birthday !== '' || fields.nickname + fields.file_as !== '' || fields.phonetic_given + fields.phonetic_family !== '' || fields.dates.length + fields.relations.length + fields.custom.length > 0

function birthdayText(t: Texts, { fill }: Format, birthday: string): string {
  const age = ageOn(birthday)
  const day = shownDay(t, birthday)
  return age === null ? day : fill('birthday.age', { day, age })
}

export function Ways({ fields }: { fields: Fields }) {
  const t = useT()
  const isPhone = useNarrow()
  const found = waysTo(t, fields)
  const isCall = ({ href }: { href: string }) => href.startsWith('tel:')
  const ways = isPhone ? [...found.filter(isCall), ...found.filter((way) => !isCall(way))] : found
  if (ways.length === 0) return null
  return (
    <Row gap={2} wrap>
      {ways.map(({ label, href }, at) => (
        <Button key={label} variant={at === 0 ? 'filled' : 'outlined'} to={href}>
          {label}
        </Button>
      ))}
    </Row>
  )
}

export function Reach({ fields }: { fields: Fields }) {
  const t = useT()
  if (!hasReach(fields)) return null
  return (
    <Section title={t('section.reach')}>
      <List label={t('section.reach')}>
        <Values base="field.email" entries={fields.emails} href={({ value }) => mailPath(value)} />
        <Values base="field.phone" entries={fields.phones} href={({ value }) => phonePath(value)} />
        {fields.addresses.map((address, at) => (
          <Linked key={at} label={t('field.address')} kind={kindOf(t, address.label)} value={lines(address)} href={mapPath(address)} />
        ))}
        <Values base="field.site" entries={fields.sites} href={({ value }) => sitePath(value)} />
        <Values base="field.chat" entries={fields.chats} href={chatPath} />
      </List>
    </Section>
  )
}

export function More({ fields }: { fields: Fields }) {
  const t = useT()
  const format = useFormat()
  if (!hasMore(fields)) return null
  const said = `${fields.phonetic_given} ${fields.phonetic_family}`.trim()
  const pairs: [string, string][] = [
    ...(fields.birthday === '' ? [] : [[t('field.birthday'), birthdayText(t, format, fields.birthday)] as [string, string]]),
    ...fields.dates.map((entry): [string, string] => [entry.label === '' ? t('field.date') : labelName(t, entry.label), shownDay(t, entry.value)]),
    ...(fields.nickname === '' ? [] : [[t('field.nickname'), fields.nickname] as [string, string]]),
    ...(fields.file_as === '' ? [] : [[t('field.file_as'), fields.file_as] as [string, string]]),
    ...(said === '' ? [] : [[t('field.phonetic'), said] as [string, string]]),
    ...fields.relations.map((entry): [string, string] => [entry.label === '' ? t('field.relation') : labelName(t, entry.label), entry.value]),
    ...fields.custom.map((entry): [string, string] => [entry.label === '' ? t('field.custom') : entry.label, entry.value]),
  ]
  return (
    <Section title={t('section.more')}>
      <Properties label={t('section.more')}>
        {pairs.map(([label, value], at) => (
          <Property key={at} label={short(label, 200)}>
            <Text>{short(value, 20_000)}</Text>
          </Property>
        ))}
      </Properties>
    </Section>
  )
}
