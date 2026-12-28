import { Button, Checkbox, Dialog, Form, List, ListItem, Row, Select, Text, TextField, useForm, useLocale, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { post } from './generated.ts'
import { ALL_AREAS, kindsOf } from './kinds.ts'
import { useText } from './model.ts'
import { sharedOptions } from './settings-shared.tsx'
import type { ProjectView } from './types.ts'

const KEY_LENGTH = 4
const SHORTEST_KEY = 2
const SPELLED: Record<string, string> = { Ä: 'AE', Ö: 'OE', Ü: 'UE', ß: 'SS' }
const WAYS = [{ kind: 'kanban', asset: 'way-board.webp' }, { kind: 'scrum', asset: 'way-sprints.webp' }] as const

export function keyFrom(name: string, taken: readonly string[]): string {
  const spelled = name.toUpperCase().normalize('NFC').replace(/[ÄÖÜß]/g, (letter) => SPELLED[letter] ?? '').normalize('NFD')
  const key = spelled.replace(/[^A-Z0-9]/g, '').replace(/^[0-9]+/, '').slice(0, KEY_LENGTH)
  if (!taken.includes(key)) return key
  const free = taken.map((_, at) => `${key}${at + 2}`).find((next) => !taken.includes(next))
  return free ?? key
}

function Ways({ kind, onKind }: { kind: string; onKind: (kind: string) => void }) {
  const t = useText()
  return (
    <List label={t('prj.project.kinds')} tiles="row">
      {WAYS.map((way) => <ListItem key={way.kind} title={t(`prj.kind.${way.kind}`)} description={t(`prj.kindHint.${way.kind}`)} lines={2} leading={[{ kind: 'picture', asset: way.asset, whole: true }]} selected={kind === way.kind} onPress={() => onKind(way.kind)} />)}
    </List>
  )
}

function Templates({ kind, onKind }: { kind: string; onKind: (kind: string) => void }) {
  const t = useText()
  const [area, setArea] = useState('')
  const kinds = kindsOf(area)
  const narrow = (next: string) => {
    const [first] = kindsOf(next)
    setArea(next)
    if (first !== undefined && !kindsOf(next).includes(kind)) onKind(first)
  }
  return (
    <>
      <Select label={t('prj.area.label')} search value={area} options={[{ value: '', label: t('prj.area.all') }, ...ALL_AREAS.map((value) => ({ value, label: t(`prj.area.${value}`) }))]} onChange={narrow} />
      <Select label={t('prj.project.kind')} search value={kind} options={kinds.map((value) => ({ value, label: t(`prj.kind.${value}`) }))} onChange={onKind} />
    </>
  )
}

type CreateProjectProps = { projects: ProjectView[]; open: boolean; examples?: boolean; onClose: () => void }

export function CreateProject({ projects, open, examples = false, onClose }: CreateProjectProps) {
  const t = useText()
  const taken = projects.map((project) => project.key)
  const name = examples ? t('prj.project.exampleName') : ''
  const form = useForm({ name, key: keyFrom(name, taken), kind: examples ? 'scrum' : 'kanban', examples, like: '', language: useLocale() })
  const { key, kind, like } = form.data
  const [isKeyed, setKeyed] = useState(false)
  const [isWide, setWide] = useState(false)
  const options = sharedOptions(projects, '')
  const asksKey = isKeyed || form.errors.key !== undefined || form.error !== undefined || (form.data.name.trim() !== '' && key.length < SHORTEST_KEY)
  const setKind = (next: string) => form.setData({ kind: next })
  const rename = (next: string) => form.setData(isKeyed ? { name: next } : { name: next, key: keyFrom(next, taken) })
  const close = () => {
    setKeyed(false)
    setWide(false)
    onClose()
  }
  const submit = () => form.post(post('/projects'), { onSuccess: () => { form.reset(); close() } })
  const typeKey = (next: string) => {
    setKeyed(true)
    form.setData({ key: next })
  }
  return (
    <Dialog title={t('prj.project.create')} open={open} onClose={close}>
      <Form error={form.error} onSubmit={submit}>
        <TextField label={t('prj.project.name')} required autoFocus maxLength={80} value={form.data.name} error={form.errors.name} onChange={rename} />
        {asksKey ? <TextField label={t('prj.project.key')} required maxLength={10} value={key} error={form.errors.key} hint={t('prj.project.keyHint')} onChange={typeKey} /> : null}
        {asksKey || key === '' ? null : (
          <Row gap={2}>
            <Text tone="muted" size="small">{t('prj.project.keySays', { key })}</Text>
            <Button variant="text" onPress={() => setKeyed(true)}>{t('prj.project.keyChange')}</Button>
          </Row>
        )}
        {open ? <Ways kind={kind} onKind={setKind} /> : null}
        {WAYS.some((way) => way.kind === kind) ? null : <Text tone="muted">{t(`prj.kindHint.${kind}`)}</Text>}
        {isWide ? <Templates kind={kind} onKind={setKind} /> : <Row><Button variant="text" onPress={() => setWide(true)}>{t('prj.project.moreKinds')}</Button></Row>}
        {isWide && options.length > 0 ? <Select label={t('prj.shared.from')} search value={like} options={[{ value: '', label: t('prj.shared.own') }, ...options]} onChange={(next) => form.setData({ like: next })} /> : null}
        {like === '' && (isWide || examples) ? <Checkbox label={t('prj.project.examples')} checked={form.data.examples} onChange={(next) => form.setData({ examples: next })} /> : null}
        <Buttons label={t('prj.create')} disabled={form.processing} onClose={close} />
      </Form>
    </Dialog>
  )
}
