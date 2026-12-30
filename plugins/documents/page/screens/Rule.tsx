import { Button, Checkbox, Dialog, PeopleField, Row, Select, Stack, Text, TextField, useEffect, useFormat, useFound, useState, useT } from '@a-cloud/ui'
import { get, post, put, type Shelf } from '../generated.ts'
import { type Draft, hasCondition, isReady, isSameTag, isSetting, isTelling, readOf, sentOf } from './draft.ts'
import { OwnInput, OwnTrial } from './OwnInput.tsx'
import { useOwn } from './own.ts'
import { OneOf } from './Fields.tsx'
import { useKinds } from './said.ts'
import type { Browsing } from './useShelf.ts'
import { NOTHING, queryOf } from './wanted.ts'

const PAUSE = 400
const MANY = 12
const LONGEST = 200

type Put = (more: Partial<Draft>) => void
type Part = { draft: Draft; put: Put; shelf: Shelf; isMore: boolean }

function When({ draft, put, shelf }: Omit<Part, 'isMore'>) {
  const t = useT()
  const { moment, days, isBefore, base, day_field } = draft
  const ownDays = shelf.fields.filter(({ sort }) => sort === 'day')
  const from = [...(['date', 'added'] as const).map((value) => ({ value: String(value), label: t(`base.${value}`) })), ...ownDays.map(({ id, name }) => ({ value: String(id), label: name }))]
  const setBase = (next: string) => put(next === 'date' || next === 'added' ? { base: next, day_field: null } : { base: 'own', day_field: Number(next) })
  const isWrong = !/^\d{1,4}$/.test(days.trim())
  return (
    <Stack gap={3}>
      <Select
        label={t('rule.moment')}
        value={moment}
        options={(['fits', 'changed', 'day'] as const).map((value) => ({ value, label: t(`moment.${value}`) }))}
        onChange={(next) => put({ moment: next === 'day' || next === 'changed' ? next : 'fits' })}
      />
      {moment === 'day' ? (
        <>
          <Row gap={2}>
            <TextField label={t('rule.days')} value={days} error={isWrong ? t('rule.days.wrong') : undefined} onChange={(next) => put({ days: next })} />
            <Select label={t('rule.way')} value={isBefore ? 'before' : 'after'} options={(['after', 'before'] as const).map((value) => ({ value, label: t(`way.${value}`) }))} onChange={(next) => put({ isBefore: next === 'before' })} />
          </Row>
          <Select label={t('rule.base')} value={base === 'own' ? String(day_field) : base} options={from} onChange={setBase} />
        </>
      ) : null}
    </Stack>
  )
}

function Conditions({ draft, put, shelf, isMore }: Part) {
  const t = useT()
  const { offered } = useKinds()
  const { sender, words, is_kind, has_tag, place } = draft
  const isGone = place !== null && !shelf.folders.some(({ id }) => id === place)
  const folders = [{ value: '', label: t('rule.anywhere') }, ...(isGone ? [{ value: String(place), label: t('rule.gone') }] : []), ...shelf.folders.map(({ id, name }) => ({ value: String(id), label: name }))]
  return (
    <Stack gap={3}>
      <Text tone="muted">{t('rule.when')}</Text>
      <OneOf label={t('rule.sender')} value={null} proposed={sender} options={shelf.senders} onName={(name) => put({ sender: name })} />
      <TextField label={t('rule.words')} value={words} maxLength={LONGEST} onChange={(next) => put({ words: next })} />
      {isMore || is_kind ? <OneOf label={t('rule.is_kind')} value={null} proposed={is_kind} options={offered(shelf.kinds)} onName={(name) => put({ is_kind: name })} /> : null}
      {isMore || has_tag ? <OneOf label={t('rule.has_tag')} value={null} proposed={has_tag} options={shelf.tags} onName={(name) => put({ has_tag: name })} /> : null}
      {isMore || place !== null ? <Select label={t('rule.place')} search={folders.length > MANY} value={place === null ? '' : String(place)} options={folders} onChange={(next) => put({ place: next === '' ? null : Number(next) })} /> : null}
      {shelf.fields.length > 0 && (isMore || draft.if_field !== null) ? <OwnTrial live fields={shelf.fields} value={{ field: draft.if_field, holds: draft.if_holds, least: draft.if_least, most: draft.if_most, empty: false }} onChange={(next) => put({ if_field: next.field, if_holds: next.holds, if_least: next.least, if_most: next.most })} /> : null}
    </Stack>
  )
}

function Results({ draft, put, shelf, isMore, browsing }: Part & { browsing: Browsing }) {
  const t = useT()
  const { offered } = useKinds()
  const { tag, kind, names, takes, tells_me, people, note } = draft
  const fillable = shelf.fields.filter(({ sort }) => sort !== 'link')
  const own = fillable.find(({ id }) => id === draft.own)
  const { found, onSearch } = useFound(async (words: string) => {
    const all = await browsing.act.ask<{ id: string; name: string }[]>('get', get('/people'), { words })
    return { query: words, people: (all ?? []).map(({ id, name }) => ({ id, title: name })) }
  })
  return (
    <Stack gap={3}>
      <Text tone="muted">{t('rule.then')}</Text>
      <OneOf label={t('rule.tag')} value={null} proposed={tag} options={shelf.tags} onName={(name) => put({ tag: name })} />
      <OneOf label={t('rule.kind')} value={null} proposed={kind} options={offered(shelf.kinds)} onName={(name) => put({ kind: name })} />
      {isMore || names ? <OneOf label={t('rule.names')} value={null} proposed={names} options={shelf.senders} onName={(name) => put({ names: name })} /> : null}
      {isMore || takes ? <OneOf label={t('rule.takes')} value={null} proposed={takes} options={shelf.tags} onName={(name) => put({ takes: name })} /> : null}
      {isMore || own ? <Select label={t('rule.own')} value={own ? String(own.id) : ''} options={[{ value: '', label: t('own.none') }, ...fillable.map(({ id, name }) => ({ value: String(id), label: name }))]} onChange={(next) => put({ own: next === '' ? null : Number(next), own_text: '' })} /> : null}
      {own ? <OwnInput live field={own} label={t('own.is')} value={draft.own_text} onChange={(next) => put({ own_text: next })} /> : null}
      {isSameTag(draft) ? <Text tone="danger">{t('rule.same')}</Text> : null}
      <Checkbox label={t('rule.tells_me')} checked={tells_me} onChange={(next) => put({ tells_me: next === true })} />
      {isMore || people.length > 0 ? (
        <PeopleField
          label={t('rule.people')}
          placeholder={t('rule.people.add')}
          hint={t('rule.people.text')}
          suggestedOnly
          value={people.map(({ id, name }) => ({ id, title: name }))}
          found={found}
          onSearch={onSearch}
          onChange={(next) => put({ people: next.filter(({ typed }) => !typed).map(({ id, title }) => ({ id, name: title })) })}
        />
      ) : null}
      {isTelling(draft) ? <TextField label={t('rule.note')} value={note} maxLength={LONGEST} onChange={(next) => put({ note: next })} /> : null}
    </Stack>
  )
}

function useTried({ sender, words, is_kind, has_tag, place, if_field, if_holds, if_least, if_most }: Draft, shelf: Shelf, browsing: Browsing): number | null {
  const { offered } = useKinds()
  const [tried, setTried] = useState<number | null>(null)
  const idOf = (names: { id: number; name: string }[], name: string) => (name === '' ? null : (names.find((one) => one.name === name)?.id ?? 0))
  const kind = is_kind === '' ? null : offered(shelf.kinds).find(({ name }) => name === is_kind)
  const wanted = {
    ...NOTHING,
    words,
    place,
    field: if_field,
    holds: if_holds || null,
    least: if_least || null,
    most: if_most || null,
    sender: idOf(shelf.senders, sender),
    tag: idOf(shelf.tags, has_tag),
    class: kind?.code ?? null,
    kind: kind === null || kind?.code ? null : (kind?.id ?? 0),
  }
  const isNone = [wanted.sender, wanted.tag, wanted.kind].includes(0)
  const query = queryOf(wanted)
  const asked = JSON.stringify(query)
  useEffect(() => {
    if (isNone) return setTried(0)
    let isLate = false
    const timer = setTimeout(async () => {
      const next = await browsing.act.ask<number>('get', get('/rules/tried'), query)
      if (next !== undefined && !isLate) setTried(next)
    }, PAUSE)
    return () => {
      isLate = true
      clearTimeout(timer)
    }
  }, [asked, isNone])
  return tried
}

export function Rule({ id, start, shelf, browsing, onClose }: { id: number | null; start: Draft; shelf: Shelf; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { many } = useFormat()
  const { read } = useOwn()
  const [draft, setDraft] = useState(start)
  const [isMore, setMore] = useState(false)
  const tried = useTried(readOf(draft, shelf.fields, read) ?? draft, shelf, browsing)
  const putDraft = (more: Partial<Draft>) => setDraft((before) => ({ ...before, ...more }))
  const save = async () => {
    const whole = readOf(draft, shelf.fields, read)
    if (!whole) return browsing.act.say(t('own.wrong'))
    const sent = sentOf(whole)
    const { act } = browsing
    const done = { done: isSetting(draft) ? ('rule.kept' as const) : ('rule.kept.telling' as const) }
    const isKept = await (id === null ? act.run('post', post('/rules'), sent, done) : act.run('put', put(`/rules/${id}`), sent, done))
    if (isKept) onClose()
  }
  const part = { draft, put: putDraft, shelf, isMore }
  return (
    <Dialog title={t(id === null ? 'rule.add' : 'rule.change')} open onClose={onClose} confirm={{ label: t('save'), disabled: !isReady(draft) }} onConfirm={() => void save()}>
      <Stack gap={4}>
        <When draft={draft} put={putDraft} shelf={shelf} />
        <Conditions {...part} />
        <Results {...part} browsing={browsing} />
        {isMore ? null : <Button variant="text" onPress={() => setMore(true)}>{t('rule.more')}</Button>}
        <Text tone="muted">{[tried === null || !hasCondition(draft) ? '' : many('rule.tried', tried), isTelling(draft) ? t('rule.silent') : ''].filter(Boolean).join(' ')}</Text>
      </Stack>
    </Dialog>
  )
}
