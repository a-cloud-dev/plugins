import { AppHeader, Button, Callout, Form, Hotkey, MultiSelectField, Row, Select, Stack, StatusChip, Tabs, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { FieldSet } from '../parts/Fields.tsx'
import { Many } from '../parts/Many.tsx'
import { PhotoField } from '../parts/PhotoField.tsx'
import { AddField } from '../parts/Rows.tsx'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { EXTRAS, cleaned, filled, heading, isEmpty, patchOf, started, type Extra } from '../shared/draft.ts'
import { fill } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import { canWrite, usual, type Fields, type FrameData, type Person } from '../shared/types.ts'

export type EditPersonData = { frame: FrameData; person: Person | null; label: string; book: string; name: string }

const PREPARED: Pick<Fields, 'emails' | 'phones'> = { emails: [{ label: 'home', value: '' }], phones: [{ label: 'mobile', value: '' }] }

const prepared = (fields: Fields): Fields => ({ ...fields, emails: fields.emails.length > 0 ? fields.emails : PREPARED.emails, phones: fields.phones.length > 0 ? fields.phones : PREPARED.phones })

function useDraft({ person, label, book, name, frame }: EditPersonData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [before] = useState(person?.fields ?? started(name, label))
  const [version] = useState(person?.version ?? '')
  const [fields, setFields] = useState(prepared(before))
  const [photo, setPhoto] = useState<string | null>(null)
  const [target, setTarget] = useState(frame.books.find((one) => one.id === book && canWrite(one))?.id ?? usual(frame.books)?.id ?? '')
  const [clash, setClash] = useState<string[]>([])
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const back = person ? `/c/${person.id}` : withQuery('/', { label })
  const send = async (force: boolean, more: boolean) => {
    const errors = person
      ? await visit('put', `/c/${person.id}`, { patch: patchOf(before, fields), photo, version, force })
      : await visit('post', '/c', { fields: cleaned(fields), photo, book: target, more })
    setClash(errors.conflict?.split(',') ?? [])
    const [failure] = Object.values(errors)
    setError(errors.conflict === undefined ? (failure ?? '') : '')
    return failure === undefined
  }
  const save = async (force = false, more = false) => {
    if (busy) return
    if (isEmpty(fields)) return setError(t('person.empty'))
    setBusy(true)
    const done = await send(force, more)
    setBusy(false)
    if (!done) return
    if (person) return void visit('get', back)
    act.say(fill(t('person.created'), { name: heading(fields) }))
    setFields(prepared(started('', label)))
    setPhoto(null)
  }
  return { act, fields, photo, setPhoto, target, setTarget, clash, error, busy, back, save, change: (changes: Partial<Fields>) => setFields((held) => ({ ...held, ...changes })) }
}

type Draft = ReturnType<typeof useDraft>

const NAMES: Record<string, string> = { emails: 'field.email', phones: 'field.phone', addresses: 'field.address', sites: 'field.site', chats: 'field.chat', dates: 'field.date', relations: 'field.relation', labels: 'nav.labels', starred: 'starred' }
const OWN = ['given', 'family', 'middle', 'prefix', 'suffix', 'nickname', 'company', 'department', 'job', 'birthday', 'notes', 'custom']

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
  const names = [...new Set([...frame.labels.map((one) => one.name), ...fields.labels])].slice(0, 500)
  const books = frame.books.filter(canWrite)
  return (
    <Form label={t(person ? 'person.edit' : 'person.new')} error={draft.error === '' ? undefined : draft.error} onSubmit={() => void draft.save()}>
      <Clash draft={draft} />
      <PhotoField name={heading(fields)} stored={person?.photo ?? false} photo={draft.photo} onChange={draft.setPhoto} />
      <FieldSet fields={fields} extras={extras} fresh onChange={draft.change} />
      <AddField left={left.map((id) => ({ id, label: t(`extra.${id}`) }))} onAdd={(id) => setAdded([...added, id as Extra])} />
      <Stack gap={3}>
        {names.length === 0 ? null : <MultiSelectField label={t('nav.labels')} values={fields.labels.slice(0, 100)} options={names.map((value) => ({ value, label: value }))} onChange={(labels) => draft.change({ labels })} />}
        {person === null && books.length > 1 ? <Select label={t('book')} value={draft.target} options={books.map((one) => ({ value: one.id, label: one.name }))} onChange={draft.setTarget} /> : null}
      </Stack>
    </Form>
  )
}

export function EditPerson(data: EditPersonData) {
  const t = useT()
  const visit = useVisit()
  const draft = useDraft(data)
  const { person, frame, label } = data
  const [mode, setMode] = useState('one')
  const title = t(person ? 'person.edit' : 'person.new')
  const single = person !== null || mode === 'one'
  const here = person ? `/c/${person.id}/edit` : withQuery('/new', { label })
  return (
    <Frame title={title} frame={{ ...frame, undo: null }} at="person" act={draft.act} here={here} readable>
      <AppHeader title={heading(draft.fields) || title}>
        <Bar>
          <Button onPress={() => void visit('get', draft.back)}>{t('cancel')}</Button>
          {person === null && single ? (
            <Button disabled={draft.busy} onPress={() => void draft.save(false, true)}>
              {t('save.more')}
            </Button>
          ) : null}
          {single ? (
            <Button variant="filled" disabled={draft.busy} onPress={() => void draft.save()}>
              {t('save')}
            </Button>
          ) : null}
        </Bar>
      </AppHeader>
      {person === null ? <Tabs label={t('person.new')} items={[{ id: 'one', label: t('person.one') }, { id: 'many', label: t('person.many') }]} active={mode} onChange={setMode} /> : null}
      {label === '' || person ? null : <StatusChip label={fill(t('person.label'), { label })} />}
      {single ? <Editor key={draft.act.message} data={data} draft={draft} /> : <Many act={draft.act} label={label} book={draft.target} />}
      <Hotkey keys="mod+enter" label={t('save')} onPress={() => (single ? void draft.save() : undefined)} />
      <Hotkey keys="escape" label={t('cancel')} onPress={() => void visit('get', draft.back)} />
    </Frame>
  )
}
