import type { Base, Moment, Shelf, Workflow } from '../generated.ts'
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
}

export const BLANK: Draft = { moment: 'fits', base: 'date', days: '14', isBefore: false, sender: '', words: '', is_kind: '', has_tag: '', place: null, names: '', kind: '', tag: '', takes: '', tells_me: false, people: [], note: '' }

export const draftOf = (rule: Workflow, { senders, kinds, tags }: Shelf): Draft => ({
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
})

export const isTelling = ({ tells_me, people }: Draft): boolean => tells_me || people.length > 0

export const isSameTag = ({ tag, takes }: Draft): boolean => tag !== '' && tag === takes

export const hasCondition = ({ sender, words, is_kind, has_tag, place }: Draft): boolean => [sender, words.trim(), is_kind, has_tag].some((one) => one !== '') || place !== null

export const isSetting = ({ names, kind, tag, takes }: Draft): boolean => [names, kind, tag, takes].some((one) => one !== '')

export const isReady = (draft: Draft): boolean => {
  const { moment, days } = draft
  const isDay = moment !== 'day' || /^\d{1,4}$/.test(days.trim())
  return (hasCondition(draft) || moment !== 'fits') && (isSetting(draft) || isTelling(draft)) && isDay && !isSameTag(draft)
}

export const sentOf = ({ isBefore, days, people, note, ...draft }: Draft) => ({
  ...draft,
  days: draft.moment === 'day' ? Number(days) * (isBefore ? -1 : 1) : 0,
  people: people.map(({ id }) => id),
  note: isTelling({ ...draft, isBefore, days, people, note }) ? note : '',
})
