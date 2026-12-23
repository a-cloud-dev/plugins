import { Properties, Property, Section, Text, useT } from '@a-cloud/ui'
import { ageOn, chatPath, labelName, lines, mailPath, mapPath, phonePath, shownDay, sitePath } from '../shared/people.ts'
import { fill } from '../shared/format.ts'
import type { Fields, Labeled } from '../shared/types.ts'
import { waysAsMarks, waysTo } from '../shared/ways.ts'
import { Linked } from './Linked.tsx'

type Texts = ReturnType<typeof useT>

const titled = (t: Texts, base: string, label: string): string => (label === '' ? t(base) : `${t(base)} (${labelName(t, label)})`)

function Values({ base, entries, href }: { base: string; entries: Labeled[]; href: (entry: Labeled) => string | null }) {
  const t = useT()
  return (
    <>
      {entries.map((entry, at) => (
        <Linked key={at} label={titled(t, base, entry.label)} value={entry.value} href={href(entry)} />
      ))}
    </>
  )
}

const hasReach = (fields: Fields): boolean => fields.emails.length + fields.phones.length + fields.addresses.length + fields.sites.length + fields.chats.length > 0

const hasMore = (fields: Fields): boolean => fields.birthday !== '' || fields.nickname + fields.file_as !== '' || fields.phonetic_given + fields.phonetic_family !== '' || fields.dates.length + fields.relations.length + fields.custom.length > 0

function birthdayText(t: Texts, birthday: string): string {
  const age = ageOn(birthday)
  const day = shownDay(t, birthday)
  return age === null ? day : fill(t('birthday.age'), { day, age })
}

export function Reach({ fields }: { fields: Fields }) {
  const t = useT()
  if (!hasReach(fields)) return null
  const ways = waysTo(t, fields)
  return (
    <Section title={t('section.reach')} facts={ways.length > 0 ? waysAsMarks(ways) : undefined}>
      <Properties label={t('section.reach')}>
        <Values base="field.email" entries={fields.emails} href={({ value }) => mailPath(value)} />
        <Values base="field.phone" entries={fields.phones} href={({ value }) => phonePath(value)} />
        {fields.addresses.map((address, at) => (
          <Linked key={at} label={titled(t, 'field.address', address.label)} value={lines(address)} href={mapPath(address)} />
        ))}
        <Values base="field.site" entries={fields.sites} href={({ value }) => sitePath(value)} />
        <Values base="field.chat" entries={fields.chats} href={chatPath} />
      </Properties>
    </Section>
  )
}

export function More({ fields }: { fields: Fields }) {
  const t = useT()
  if (!hasMore(fields)) return null
  const said = `${fields.phonetic_given} ${fields.phonetic_family}`.trim()
  const pairs: [string, string][] = [
    ...(fields.birthday === '' ? [] : [[t('field.birthday'), birthdayText(t, fields.birthday)] as [string, string]]),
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
          <Property key={at} label={label.slice(0, 200)}>
            <Text>{value}</Text>
          </Property>
        ))}
      </Properties>
    </Section>
  )
}
