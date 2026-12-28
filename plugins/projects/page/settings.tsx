import { Button, Callout, ColourField, Dialog, List, ListColumn, ListItem, Row, Section, Select, Stack, TextField, useRemember, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct, useTurn } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post, put, remove } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { useText } from './model.ts'
import { Boards } from './settings-boards.tsx'
import { Automation } from './settings-automation.tsx'
import { CodeSources } from './settings-code.tsx'
import { Forms } from './settings-forms.tsx'
import { Components } from './settings-components.tsx'
import { WorkingDays } from './settings-days.tsx'
import { Fields } from './settings-lists.tsx'
import { Types } from './settings-types.tsx'
import { People, Permissions } from './settings-people.tsx'
import { Security } from './settings-security.tsx'
import { Notice, Sharing, UsedBy } from './settings-shared.tsx'
import { Workflow } from './settings-workflow.tsx'
import { Shell } from './shell.tsx'
import type { BoardRef, CodeSource, Config, DaysOff, Drawing, FormView, Frame, Person, ProjectView, Rule, RuleLine, Shared } from './types.ts'
import { isChanged, useUnsaved } from './unsaved.ts'

export type Send = (method: 'post' | 'put' | 'delete', path: string, body?: object) => Promise<boolean>

export type SettingsProps = { project: ProjectView; config: Config; boards: BoardRef[]; rules: Rule[]; runs: RuleLine[]; forms: FormView[]; people: Person[]; projects: ProjectView[]; shared: Shared; daysOff: DaysOff; drawing: Drawing; sources: CodeSource[]; servers: string[]; refresh: () => void; change: (change: object) => Promise<boolean>; send: Send }

const GROUPS = [
  ['people', ['members', 'rights', 'security']],
  ['work', ['types', 'fields', 'workflow', 'boards', 'components', 'forms']],
  ['links', ['rules', 'code']],
] as const
const PARTS = ['details', ...GROUPS.flatMap(([, parts]) => parts)] as const
type Part = (typeof PARTS)[number]
const SHARED: Part[] = ['workflow', 'types', 'fields']

const COLOURS = [
  ['#1a73e8', 'blue'],
  ['#4f5bd5', 'indigo'],
  ['#9334e6', 'violet'],
  ['#d01884', 'pink'],
  ['#d93025', 'red'],
  ['#e8710a', 'orange'],
  ['#b06000', 'amber'],
  ['#188038', 'green'],
  ['#12858d', 'teal'],
  ['#5f6368', 'gray'],
] as const

function Details(props: SettingsProps) {
  const { project, people, projects, shared, change, send } = props
  const t = useText()
  const visit = useTurn()
  const [draft, setDraft] = useState({ name: project.name, description: project.description, color: project.color })
  useUnsaved('editor', isChanged(draft, { name: project.name, description: project.description, color: project.color }))
  const [asking, setAsking] = useState(false)
  const [typed, setTyped] = useState('')
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const path = put(`/projects/${project.key}`)
  const update = (changes: object) => void send('put', path, { project: changes })
  const lead = project.leadId ?? ''
  const leads = people.some((person) => person.id === lead) || lead === '' ? people : [{ id: lead, name: project.leadName ?? t('prj.deletedUser') }, ...people]
  return (
    <Stack gap={4}>
      <TextField label={t('prj.project.name')} required maxLength={80} value={draft.name} onChange={(name) => set({ name })} />
      <TextField label={t('prj.project.description')} multiline maxLength={4000} value={draft.description} onChange={(description) => set({ description })} />
      <ColourField label={t('prj.project.colour')} value={COLOURS.find(([value]) => value === draft.color)?.[1] ?? ''} options={COLOURS.map(([, name]) => ({ value: name, label: t(`prj.colour.${name}`) }))} onChange={(name) => set({ color: COLOURS.find((entry) => entry[1] === name)?.[0] ?? draft.color })} />
      <Select label={t('prj.project.lead')} search value={lead} options={leads.map((person) => ({ value: person.id, label: person.name, mark: { kind: 'avatar', name: person.name } }))} onChange={(leadId) => update({ leadId })} />
      <Row gap={2} wrap>
        <Button variant="filled" disabled={draft.name.trim() === ''} onPress={() => update(draft)}>{t('prj.save')}</Button>
        <Button variant="outlined" onPress={() => update({ archived: !project.archived })}>{t(project.archived ? 'prj.project.unarchive' : 'prj.project.archive')}</Button>
      </Row>
      <Sharing project={project} projects={projects} shared={shared} change={change} />
      {project.kind === 'scrum' ? <WorkingDays {...props} /> : null}
      <Section title={t('prj.project.delete')}>
        <Row gap={2}><Button variant="danger" onPress={() => setAsking(true)}>{t('prj.delete')}</Button></Row>
      </Section>
      <Dialog title={`${t('prj.project.delete')}: ${project.name}`} description={t('prj.project.deleteHint', { key: project.key })} open={asking} onClose={() => setAsking(false)}>
        <TextField label={t('prj.project.key')} value={typed} onChange={setTyped} />
        <Buttons label={t('prj.project.delete')} disabled={typed.trim().toUpperCase() !== project.key} danger onYes={() => void visit('delete', remove(`/projects/${project.key}`))} onClose={() => setAsking(false)} />
      </Dialog>
    </Stack>
  )
}

function Shown({ part, ...props }: SettingsProps & { part: Part }) {
  if (part === 'members') return <People {...props} />
  if (part === 'rights') return <Permissions {...props} />
  if (part === 'security') return <Security {...props} />
  if (SHARED.includes(part)) {
    if (props.shared.from !== null) return <Notice shared={props.shared} change={props.change} />
    return (
      <Stack gap={4}>
        <UsedBy shared={props.shared} />
        {part === 'workflow' ? <Workflow {...props} /> : part === 'types' ? <Types {...props} /> : <Fields {...props} />}
      </Stack>
    )
  }
  if (part === 'boards') return <Boards {...props} />
  if (part === 'components') return <Components {...props} />
  if (part === 'forms') return <Forms {...props} />
  if (part === 'code') return <CodeSources {...props} />
  if (part === 'rules') return <Automation {...props} />
  return <Details {...props} />
}

function PartList({ parts, chosen, onChoose }: { parts: readonly Part[]; chosen: Part; onChoose: (part: Part) => void }) {
  const t = useText()
  return (
    <List>
      {parts.map((part) => <ListItem key={part} id={`part-${part}`} title={t(`prj.settings.${part}`)} selected={part === chosen} onPress={() => onChoose(part)} />)}
    </List>
  )
}

type ProjectSettingsProps = { frame: Frame; project: ProjectView; config: Config; boards: BoardRef[]; rules: Rule[]; runs: RuleLine[]; forms: FormView[]; people: Person[]; shared: Shared; days_off: DaysOff; drawing: Drawing; sources: CodeSource[]; servers: string[] }

export function ProjectSettings({ frame, project, config, boards, rules, runs, forms, people, shared, days_off, drawing, sources, servers }: ProjectSettingsProps) {
  const t = useText()
  const { act, error } = useAct()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [stored, setPart] = useRemember('details', 'settings.part')
  const part = PARTS.find((entry) => entry === stored) ?? 'details'
  const [isOpen, setOpen] = useState(false)
  const choose = (next: Part) => {
    setPart(next)
    setOpen(true)
  }
  const back = get(`/${project.key}/settings`)
  const send: Send = (method, path, body = {}) => act(method, path, { ...body, back })
  const change = (body: object) => send('post', post(`/${project.key}/config`), { change: body })
  return (
    <Shell frame={frame} title={project.name} active="settings" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ListColumn label={t('prj.tab.settings')} open={isOpen} onBack={() => setOpen(false)}>
        <PartList parts={['details']} chosen={part} onChoose={choose} />
        {GROUPS.map(([group, parts]) => (
          <Section key={group} title={t(`prj.settings.${group}`)}>
            <PartList parts={parts} chosen={part} onChoose={choose} />
          </Section>
        ))}
      </ListColumn>
      <ProjectHeader project={project} active="settings" back={back} />
      <Stack gap={4}>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        <Shown part={part} project={project} config={config} boards={boards} rules={rules} runs={runs} forms={forms} people={people} projects={frame.projects} shared={shared} daysOff={days_off} drawing={drawing} sources={sources} servers={servers} refresh={() => void visit('get', back)} change={change} send={send} />
      </Stack>
    </Shell>
  )
}
