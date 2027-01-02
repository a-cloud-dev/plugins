import type { Base, Moment, OwnField, Shelf, Workflow } from '../generated.ts'
import { nameOf } from './said.ts'

export type Draft = {
  moment: Moment
  base: Base
  days: string
  isBefore: boolean
  sender: string
  words: string
  is_kind: string
  has_tag: string
  place: number | null
  names: string
  kind: string
  tag: string
  takes: string
  tells_me: boolean
  people: { id: string; name: string }[]
  note: string
  if_field: number | null
  if_holds: string
  if_least: string
  if_most: string
  own: number | null
  own_text: string
  day_field: number | null
}

type Said = (field: OwnField | undefined, text: string) => string | null

export const BLANK: Draft = { moment: 'fits', base: 'date', days: '14', isBefore: false, sender: '', words: '', is_kind: '', has_tag: '', place: null, names: '', kind: '', tag: '', takes: '', tells_me: false, people: [], note: '', if_field: null, if_holds: '', if_least: '', if_most: '', own: null, own_text: '', day_field: null }

export const draftOf = (rule: Workflow, { senders, kinds, tags, fields }: Shelf, typed: Said): Draft => ({
  moment: rule.moment,
  base: rule.base,
  days: rule.moment === 'day' ? String(Math.abs(rule.days)) : BLANK.days,
  isBefore: rule.days < 0,
  sender: nameOf(senders, rule.sender),
  words: rule.words,
  is_kind: nameOf(kinds, rule.is_kind),
  has_tag: nameOf(tags, rule.has_tag),
  place: rule.place,
  names: nameOf(senders, rule.names),
  kind: nameOf(kinds, rule.kind),
  tag: nameOf(tags, rule.tag),
  takes: nameOf(tags, rule.takes),
  tells_me: rule.tells_me,
  people: rule.people,
  note: rule.note,
  if_field: rule.if_field,
  if_holds: rule.if_holds ?? '',
  if_least: typed(fields.find(({ id }) => id === rule.if_field), rule.if_least ?? '') ?? '',
  if_most: typed(fields.find(({ id }) => id === rule.if_field), rule.if_most ?? '') ?? '',
  own: rule.own,
  own_text: typed(fields.find(({ id }) => id === rule.own), rule.own_text ?? '') ?? '',
  day_field: rule.day_field,
})

export const isTelling = ({ tells_me, people }: Draft): boolean => tells_me || people.length > 0

export const isSameTag = ({ tag, takes }: Draft): boolean => tag !== '' && tag === takes

export const hasCondition = ({ sender, words, is_kind, has_tag, place, if_field }: Draft): boolean => [sender, words.trim(), is_kind, has_tag].some((one) => one !== '') || place !== null || if_field !== null

export const isSetting = ({ names, kind, tag, takes, own }: Draft): boolean => [names, kind, tag, takes].some((one) => one !== '') || own !== null

export const isReady = (draft: Draft): boolean => {
  const { moment, days, base, day_field, own, own_text } = draft
  const isWhole = (own === null || own_text.trim() !== '') && (moment !== 'day' || base !== 'own' || day_field !== null)
  const isDay = moment !== 'day' || /^\d{1,4}$/.test(days.trim())
  return (hasCondition(draft) || moment !== 'fits') && (isSetting(draft) || isTelling(draft)) && isDay && isWhole && !isSameTag(draft)
}

export const readOf = (draft: Draft, fields: OwnField[], read: Said): Draft | null => {
  const asked = fields.find(({ id }) => id === draft.if_field)
  const if_least = read(asked, draft.if_least)
  const if_most = read(asked, draft.if_most)
  const own_text = read(fields.find(({ id }) => id === draft.own), draft.own_text)
  return if_least === null || if_most === null || own_text === null ? null : { ...draft, if_least, if_most, own_text }
}

export const sentOf = ({ isBefore, days, people, note, ...draft }: Draft) => ({
  ...draft,
  days: draft.moment === 'day' ? Number(days) * (isBefore ? -1 : 1) : 0,
  people: people.map(({ id }) => id),
  note: isTelling({ ...draft, isBefore, days, people, note }) ? note : '',
})
