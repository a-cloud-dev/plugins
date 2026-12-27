import { Button, Callout, Form, Hotkey, Menu, MultiSelectField, Row, Select, Stack, StatusChip, Tabs, Text, TextField, useCall, useState, useT, useVisit } from '@a-cloud/ui'
import { FieldSet } from '../parts/Fields.tsx'
import { Many } from '../parts/Many.tsx'
import { PhotoField } from '../parts/PhotoField.tsx'
import { AddField, blank } from '../parts/Rows.tsx'
import { Frame } from '../shared/Frame.tsx'
import { reasonOf, useAct } from '../shared/act.ts'
import { EXTRAS, cleaned, filled, heading, isEmpty, isList, patchOf, started, type Extra } from '../shared/draft.ts'
import { fill, fits } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import { acted } from '../shared/undo.ts'
import { useWritten, type Written } from '../shared/unsaved.tsx'
import { split } from '../shared/labels.ts'
import { canWrite, usual, type Fields, type FrameData, type Person } from '../shared/types.ts'

type EditPersonData = { frame: FrameData; person: Person | null; label: string; book: string; name: string }

const PREPARED: Pick<Fields, 'emails' | 'phones'> = { emails: [{ label: 'home', value: '' }], phones: [{ label: 'mobile', value: '' }] }

const prepared = (fields: Fields): Fields => ({ ...fields, emails: fields.emails.length > 0 ? fields.emails : PREPARED.emails, phones: fields.phones.length > 0 ? fields.phones : PREPARED.phones })

const placeOf = ({ person, label, book, name }: EditPersonData): string => (person ? `/c/${person.id}/edit` : withQuery('/new', { label, book, name }))

function useForm(data: EditPersonData) {
  const { person, label, name } = data
  const { held, keep, forget } = useWritten(placeOf(data))
  const fresh = { title: '', version: person?.version ?? '', before: person?.fields ?? started(name, label), photo: null }
  const [now, setNow] = useState<Written>(() => held ?? { ...fresh, fields: prepared(fresh.before) })
  const [isBack, setBack] = useState(held !== undefined)
  const put = (changes: Partial<Written>) => {
    const next = { ...now, ...changes }
    next.title = heading(next.fields)
    setNow(next)
    keep(next)
  }
  const restart = (before: Fields) => {
    forget()
    setBack(false)
    setNow({ ...fresh, before, fields: prepared(before) })
  }
  return { now, isBack, put, restart, forget, discard: () => restart(fresh.before) }
}

function useDraft(data: EditPersonData) {
  const { person, label, book, frame } = data
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const call = useCall()
  const { now, isBack, put, restart, forget, discard } = useForm(data)
  const { before, version, fields, photo } = now
  const [target, setTarget] = useState(frame.books.find((one) => one.id === book && canWrite(one))?.id ?? usual(frame.books)?.id ?? '')
  const [clash, setClash] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const back = person ? `/c/${person.id}` : withQuery('/', { label })
  const send = async (force: boolean) => {
    acted()
    const { data, errors } = person
      ? await call('put', `/c/${person.id}`, { patch: patchOf(before, fields), photo, version, force })
      : await call('post', '/c', { fields: cleaned(fields), photo, book: target })
    setClash(errors.conflict?.split(',') ?? [])
    const failure = reasonOf(t, errors)
    setError(errors.conflict === undefined ? (failure ?? '') : '')
    return failure === undefined ? { made: data } : null
  }
  const save = async (force = false, more = false) => {
    if (busy) return
    if (isEmpty(fields)) return setError(t('person.empty'))
    setBusy(true)
    const sent = await send(force)
    setBusy(false)
    if (sent === null) return
    forget()
    if (person) return void visit('get', back)
    if (!more) return void visit('get', `/c/${sent.made}`)
    act.say(fill(t('person.created'), { name: heading(fields) }))
    restart(started('', label))
  }
  return { act, fields, photo, isBack, discard, forget, setPhoto: (next: string | null) => put({ photo: next }), target, setTarget, clash, error, busy, back, save, change: (changes: Partial<Fields>) => put({ fields: { ...fields, ...changes } }) }
}

type Draft = ReturnType<typeof useDraft>

const NAMES: Record<string, string> = { emails: 'field.email', phones: 'field.phone', addresses: 'field.address', sites: 'field.site', chats: 'field.chat', dates: 'field.date', relations: 'field.relation', labels: 'nav.labels', starred: 'starred' }
const OWN = ['given', 'family', 'middle', 'prefix', 'suffix', 'nickname', 'file_as', 'company', 'department', 'job', 'birthday', 'notes', 'custom']

function Clash({ draft }: { draft: Draft }) {
  const t = useT()
  if (draft.clash.length === 0) return null
  const names = draft.clash.filter((name) => name in NAMES || OWN.includes(name)).map((name) => t(NAMES[name] ?? `field.${name}`))
  return (
    <Callout tone="warning" title={t('clash')}>
      <Stack gap={2}>
        <Text>{fill(t('clash.body'), { fields: names.join(', ') })}</Text>
        <Row gap={2} wrap>
          <Button onPress={() => void draft.save(true)}>{t('clash.mine')}</Button>
        </Row>
      </Stack>
    </Callout>
  )
}

function Editor({ data, draft }: { data: EditPersonData; draft: Draft }) {
  const t = useT()
  const { frame, person } = data
  const { fields } = draft
  const [added, setAdded] = useState<Extra[]>([])
  const extras = EXTRAS.filter((extra) => added.includes(extra) || filled(fields).includes(extra))
  const left = EXTRAS.filter((extra) => !extras.includes(extra))
  const { usable, foreign } = split(fields.labels)
  const names = [...new Set([...frame.labels.map((one) => one.name), ...usable])].slice(0, 500)
  const books = frame.books.filter(canWrite)
  const add = (extra: Extra) => {
    setAdded([...added, extra])
    if (isList(extra)) draft.change({ [extra]: [blank(extra, [])] })
  }
  return (
    <Form label={t(person ? 'person.edit' : 'person.new')} error={draft.error === '' ? undefined : draft.error} onSubmit={() => void draft.save()}>
      <Clash draft={draft} />
      {draft.isBack ? (
        <Row gap={2} wrap>
          <Text tone="muted">{t('unsaved.back')}</Text>
          <Button variant="text" onPress={draft.discard}>
            {t('unsaved.discard')}
          </Button>
        </Row>
      ) : null}
      <PhotoField name={heading(fields)} stored={person?.photo ?? false} photo={draft.photo} onChange={draft.setPhoto} />
      <FieldSet fields={fields} extras={extras} fresh={!draft.isBack} newest={added.at(-1)} onChange={draft.change} />
      <AddField left={left.map((id) => ({ id, label: t(`extra.${id}`) }))} onAdd={(id) => add(id as Extra)} />
      <Stack gap={3}>
        <TextField label={t('field.notes')} multiline value={fields.notes} onChange={(notes) => draft.change({ notes })} />
        {names.length === 0 ? null : <MultiSelectField label={t('nav.labels')} values={usable} options={names.map((value) => ({ value, label: value }))} onChange={(labels) => draft.change({ labels: [...labels, ...foreign] })} />}
        {person === null && books.length > 1 ? <Select label={t('book')} value={draft.target} options={books.map((one) => ({ value: one.id, label: one.name }))} onChange={draft.setTarget} /> : null}
      </Stack>
    </Form>
  )
}

function Editing(data: EditPersonData) {
  const t = useT()
  const visit = useVisit()
  const draft = useDraft(data)
  const { person, frame, label } = data
  const [mode, setMode] = useState('one')
  const title = t(person ? 'person.edit' : 'person.new')
  const single = person !== null || mode === 'one'
  const here = placeOf(data)
  const cancel = () => {
    draft.forget()
    void visit('get', draft.back)
  }
  const actions = (
    <>
      <Button onPress={cancel}>{t('cancel')}</Button>
      {single ? (
        <Button variant="filled" disabled={draft.busy} onPress={() => void draft.save()}>
          {t('save')}
        </Button>
      ) : null}
      {person === null && single ? <Menu label={t('more')} icon="more" items={[{ id: 'more', label: t('save.more') }]} onChoose={() => void draft.save(false, true)} /> : null}
    </>
  )
  return (
    <Frame title={title} heading={heading(draft.fields) || title} frame={frame} at="person" act={draft.act} here={here} actions={actions} readable quiet>
      {person === null ? <Tabs label={t('person.new')} items={[{ id: 'one', label: t('person.one') }, { id: 'many', label: t('person.many') }]} active={mode} onChange={setMode} /> : null}
      {label === '' || person ? null : <StatusChip label={fill(t('person.label'), { label })} />}
      {single ? <Editor key={draft.act.message} data={data} draft={draft} /> : <Many act={draft.act} label={label} book={draft.target} />}
      <Hotkey keys="mod+enter" label={t('save')} onPress={() => (single ? void draft.save() : undefined)} />
      <Hotkey keys="escape" label={t('cancel')} onPress={() => void visit('get', draft.back)} />
    </Frame>
  )
}

function Endless({ frame, person }: { frame: FrameData; person: Person }) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={t('person.edit')} heading={heading(person.fields)} above={{ label: t('back'), to: `/c/${person.id}` }} frame={frame} at="person" act={act} here={placeOf({ frame, person, label: '', book: '', name: '' })} readable quiet>
      <Callout tone="warning">
        <Text>{t('endless')}</Text>
      </Callout>
    </Frame>
  )
}

export function EditPerson(data: EditPersonData) {
  if (data.person && !fits(data.person.fields)) return <Endless frame={data.frame} person={data.person} />
  return <Editing key={placeOf(data)} {...data} />
}
