import { Button, Checkbox, Dialog, Form, MultiSelectField, Row, Select, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, put, type PostPath } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { many, type Texts } from '../shared/format.ts'
import type { Actions, Conditions, FilterRow, Frame, LabelRow } from '../shared/types.ts'

type Props = { frame: Frame; filter?: FilterRow; start: Conditions; teller: Teller; onDone: () => void; onClose: () => void }

const IDLE: Actions = { archive: false, read: false, star: false, trash: false, spam: false, never_spam: false, labels: [], folder: '', forward: '' }
const SIMPLE = ['read', 'star', 'never_spam'] as const

const goalOf = (actions: Actions): string => (actions.trash ? 'trash' : actions.spam ? 'spam' : actions.folder !== '' ? `folder:${actions.folder}` : actions.archive ? 'archive' : '')

const aimed = (actions: Actions, goal: string): Actions => ({ ...actions, archive: goal === 'archive', trash: goal === 'trash', spam: goal === 'spam', folder: goal.startsWith('folder:') ? goal.slice(7) : '' })

const SIZES = ['0', '1', '5', '10', '20']

async function applyOlder(t: Texts, teller: Teller, id: number): Promise<void> {
  let after: string | null = null
  let changed = 0
  for (let step = 0; step < 40; step += 1) {
    const done: { changed: number; next: string | null } | null = await teller.ask('post', `/filters/${id}/apply` as PostPath, { after })
    if (done === null) return changed > 0 ? teller.add(many(t, 'filter.applied', changed)) : undefined
    changed += done.changed
    after = done.next
    if (after === null) break
  }
  teller.say(many(t, 'filter.applied', changed))
}

function Terms({ conditions, onChange: change }: { conditions: Conditions; onChange: (changes: Partial<Conditions>) => void }) {
  const t = useT()
  return (
    <>
      <TextField label={t('from')} value={conditions.from} onChange={(from) => change({ from })} />
      <TextField label={t('to')} value={conditions.to} onChange={(to) => change({ to })} />
      <TextField label={t('subject')} value={conditions.subject} onChange={(subject) => change({ subject })} />
      <TextField label={t('search.words')} value={conditions.words} onChange={(words) => change({ words })} />
      <TextField label={t('search.without')} value={conditions.without} onChange={(without) => change({ without })} />
      <Select label={t('search.larger')} value={String(conditions.larger ?? 0)} options={SIZES.map((one) => ({ value: one, label: one === '0' ? t('search.any') : `${one} MB` }))} onChange={(size) => change({ larger: Number(size) || null })} />
      <Checkbox label={t('search.files')} checked={conditions.files} onChange={(files) => change({ files })} />
    </>
  )
}

export function FilterDialog({ frame, filter, start, teller, onDone, onClose }: Props) {
  const t = useT()
  const [conditions, setConditions] = useState<Conditions>(filter?.conditions ?? start)
  const [actions, setActions] = useState<Actions>(filter?.actions ?? IDLE)
  const [older, setOlder] = useState(false)
  const [made, setMade] = useState<LabelRow[]>([])
  const change = (changes: Partial<Conditions>) => setConditions({ ...conditions, ...changes })
  const goals = [
    { value: '', label: t('filter.stay') },
    { value: 'archive', label: t('act.archive') },
    ...frame.folders.filter((folder) => folder.kind === 'folder').map((folder) => ({ value: `folder:${folder.id}`, label: `${t('act.move')}: ${folder.name}` })),
    { value: 'spam', label: t('act.spam') },
    { value: 'trash', label: t('act.trash') },
  ]
  const isEmpty = !conditions.files && !conditions.larger && [conditions.from, conditions.to, conditions.subject, conditions.words, conditions.without].every((text) => text.trim() === '')
  const isIdle = goalOf(actions) === '' && actions.labels.length === 0 && actions.forward === '' && SIMPLE.every((name) => !actions[name])
  const create = async (name: string) => {
    const label = await teller.ask<LabelRow>('post', post('/labels'), { name, colour: 'blue', hidden: false })
    if (label === null) return
    setMade((held) => [...held, label])
    setActions((held) => ({ ...held, labels: [...held.labels, label.keyword] }))
  }
  const save = async () => {
    if (isEmpty || isIdle) return
    const input = { conditions, actions, enabled: filter?.enabled ?? true }
    const id = filter ? ((await teller.ask('put', put(`/filters/${filter.id}`), input)) === null ? null : filter.id) : await teller.ask<number>('post', post('/filters'), input)
    if (id === null) return
    if (older) await applyOlder(t, teller, id)
    else teller.say(t('filter.saved'))
    onDone()
  }
  return (
    <Dialog title={filter ? t('filter.edit') : t('filter.new')} open onClose={onClose}>
      <Form onSubmit={() => void save()}>
        <Terms conditions={conditions} onChange={change} />
        <Text>{t('filter.then')}</Text>
        <Select label={t('filter.goal')} value={goalOf(actions)} options={goals} onChange={(goal) => setActions(aimed(actions, goal))} />
        <MultiSelectField label={t('nav.labels')} values={actions.labels} options={[...frame.labels, ...made].map((label) => ({ value: label.keyword, label: label.name }))} onChange={(labels) => setActions({ ...actions, labels })} onCreate={(name) => void create(name)} />
        {frame.forwards.length > 0 ? <Select label={t('filter.forward')} value={actions.forward} options={[{ value: '', label: t('filter.forward.none') }, ...frame.forwards.map((one) => ({ value: one, label: one }))]} onChange={(forward) => setActions({ ...actions, forward })} /> : null}
        <Stack gap={1}>
          {SIMPLE.map((name) => (
            <Checkbox key={name} label={t(`filter.${name}`)} checked={actions[name]} onChange={(on) => setActions({ ...actions, [name]: on })} />
          ))}
          <Checkbox label={t('filter.older')} checked={older} onChange={setOlder} />
        </Stack>
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={teller.busy || isEmpty || isIdle}>{t('save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
