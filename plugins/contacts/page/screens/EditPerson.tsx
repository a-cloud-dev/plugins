import { Button, Callout, Form, Hotkey, Menu, MultiSelectField, Row, Select, Stack, StatusChip, Tabs, Text, TextField, useCall, useState, useFormat, useT, useVisit } from '@a-cloud/ui'
import { FieldSet } from '../parts/Fields.tsx'
import { Many } from '../parts/Many.tsx'
import { PhotoField } from '../parts/PhotoField.tsx'
import { AddField, blank } from '../parts/Rows.tsx'
import { Frame } from '../shared/Frame.tsx'
import { reasonOf, useAct } from '../shared/act.ts'
import { EXTRAS, cleaned, filled, heading, isEmpty, isList, patchOf, started, type Extra } from '../shared/draft.ts'
import { fits } from '../shared/format.ts'
import { useLeave } from '../shared/leave.tsx'
import { withQuery } from '../shared/paths.ts'
import { acted } from '../shared/undo.ts'
import { split } from '../shared/labels.ts'
import { canWrite, usual, type Fields, type FrameData, type Person } from '../shared/types.ts'

type EditPersonData = { frame: FrameData; person: Person | null; label: string; book: string; name: string; picture: string }

const PREPARED: Pick<Fields, 'emails' | 'phones'> = { emails: [{ label: 'home', value: '' }], phones: [{ label: 'mobile', value: '' }] }

const prepared = (fields: Fields): Fields => ({ ...fields, emails: fields.emails.length > 0 ? fields.emails : PREPARED.emails, phones: fields.phones.length > 0 ? fields.phones : PREPARED.phones })

const NO_PHOTO: string | null = null

const placeOf = ({ person, label, book, name }: Omit<EditPersonData, 'picture'>): string => (person ? `/c/${person.id}/edit` : withQuery('/new', { label, book, name }))

const written = (fields: Fields, photo: string | null): string => JSON.stringify([cleaned(fields), photo])

function useDraft(data: EditPersonData) {
  const { person, label, book, name, frame } = data
  const t = useT()
  const { fill } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const call = useCall()
  const begin = (before: Fields) => ({ before, version: person?.version ?? '', fields: prepared(before), photo: NO_PHOTO })
  const [now, setNow] = useState(() => begin(person?.fields ?? started(name, label)))
  const { before, version, fields, photo } = now
  const [target, setTarget] = useState(frame.books.find((one) => one.id === book && canWrite(one))?.id ?? usual(frame.books)?.id ?? '')
  const [clash, setClash] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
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
    if (!more) return void visit('get', `/c/${person?.id ?? sent.made}`)
    act.say(fill('person.created', { name: heading(fields) }))
    setNow(begin(started('', label)))
  }
  return {
    act, fields, photo, target, setTarget, clash, error, busy, save,
    unsaved: written(fields, photo) !== written(before, NO_PHOTO),
    setPhoto: (next: string | null) => setNow({ ...now, photo: next }),
    change: (changes: Partial<Fields>) => setNow({ ...now, fields: { ...fields, ...changes } }),
  }
}

type Draft = ReturnType<typeof useDraft>

const NAMES: Record<string, string> = { emails: 'field.email', phones: 'field.phone', addresses: 'field.address', sites: 'field.site', chats: 'field.chat', dates: 'field.date', relations: 'field.relation', labels: 'nav.labels', starred: 'starred' }
const OWN = ['given', 'family', 'middle', 'prefix', 'suffix', 'nickname', 'file_as', 'company', 'department', 'job', 'birthday', 'notes', 'custom']

function Clash({ draft }: { draft: Draft }) {
  const t = useT()
  const { fill } = useFormat()
  if (draft.clash.length === 0) return null
  const names = draft.clash.filter((name) => name in NAMES || OWN.includes(name)).map((name) => t(NAMES[name] ?? `field.${name}`))
  return (
    <Callout tone="warning" title={t('clash')}>
      <Stack gap={2}>
        <Text>{fill('clash.body', { fields: names.join(', ') })}</Text>
        <Row gap={2} wrap>
          <Button onPress={() => void draft.save(true)}>{t('clash.mine')}</Button>
        </Row>
      </Stack>
    </Callout>
  )
}

function Editor({ data, draft }: { data: EditPersonData; draft: Draft }) {
  const t = useT()
  const visit = useVisit()
  const { frame, person } = data
  const { fields } = draft
  const [added, setAdded] = useState<Extra[]>([])
  const extras = EXTRAS.filter((extra) => added.includes(extra) || filled(fields).includes(extra))
  const left = EXTRAS.filter((extra) => !extras.includes(extra))
  const { usable, foreign } = split(fields.labels)
  const names = [...new Set([...frame.labels.map((one) => one.name), ...usable])].slice(0, 500)
  const books = frame.books.filter(canWrite)
  const pick = async (picture: string) => {
    const path = person ? withQuery(`/c/${person.id}/edit`, { picture }) : withQuery('/new', { label: data.label, book: data.book, name: data.name, picture })
    const failure = reasonOf(t, await visit('get', path, undefined, { only: ['picture'] }))
    if (failure !== undefined) draft.act.say(failure)
    return failure === undefined
  }
  const add = (extra: Extra) => {
    setAdded([...added, extra])
    if (isList(extra)) draft.change({ [extra]: [blank(extra, [])] })
  }
  return (
    <Form label={t(person ? 'person.edit' : 'person.new')} error={draft.error === '' ? undefined : draft.error} onSubmit={() => void draft.save()}>
      <Clash draft={draft} />
      <PhotoField name={heading(fields)} stored={person?.photo ?? false} photo={draft.photo} picked={data.picture} onPick={pick} onChange={draft.setPhoto} />
      <FieldSet fields={fields} extras={extras} newest={added.at(-1)} onChange={draft.change} />
      <AddField left={left.map((id) => ({ id, label: t(`extra.${id}`) }))} onAdd={(id) => add(id as Extra)} />
      <Stack gap={3}>
        <TextField label={t('field.notes')} multiline value={fields.notes} onChange={(notes) => draft.change({ notes })} />
        <MultiSelectField label={t('nav.labels')} values={usable} options={names.map((value) => ({ value, label: value }))} onChange={(labels) => draft.change({ labels: [...labels, ...foreign] })} onCreate={(name) => draft.change({ labels: [...fields.labels, name] })} />
        {person === null && books.length > 1 ? <Select label={t('book')} value={draft.target} options={books.map((one) => ({ value: one.id, label: one.name }))} onChange={draft.setTarget} /> : null}
      </Stack>
    </Form>
  )
}

function Editing(data: EditPersonData) {
  const t = useT()
  const { fill } = useFormat()
  const draft = useDraft(data)
  const { person, frame, label } = data
  const [mode, setMode] = useState('one')
  const title = t(person ? 'person.edit' : 'person.new')
  const single = person !== null || mode === 'one'
  const here = placeOf(data)
  const { leave, question } = useLeave(draft.unsaved)
  const back = person ? `/c/${person.id}` : withQuery('/', { label })
  const cancel = () => leave(back)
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
    <Frame title={title} heading={heading(draft.fields) || title} frame={frame} at="person" act={draft.act} here={here} actions={actions} above={{ label: t('cancel'), to: back }} unsaved={draft.unsaved} readable quiet>
      {question}
      {person === null ? <Tabs label={t('person.new')} items={[{ id: 'one', label: t('person.one') }, { id: 'many', label: t('person.many') }]} active={mode} onChange={setMode} /> : null}
      {label === '' || person ? null : <StatusChip label={fill('person.label', { label })} />}
      {single ? <Editor key={draft.act.message} data={data} draft={draft} /> : <Many act={draft.act} label={label} book={draft.target} />}
      <Hotkey keys="mod+enter" label={t('save')} onPress={() => (single ? void draft.save() : undefined)} />
      <Hotkey keys="escape" label={t('cancel')} onPress={cancel} />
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
