import { Button, Callout, IconButton, Row, Section, Select, Stack, Switch, Text, TextField, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { boardAddress } from './address.ts'
import { COLOURS } from './board-model.ts'
import { GROUPS } from './board-lanes.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post, put, remove } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { useText } from './model.ts'
import { Columns } from './settings-workflow.tsx'
import { Several } from './several.tsx'
import { Shell } from './shell.tsx'
import { isOwn, nameOf, ownColumn } from './own-columns.ts'
import type { BoardSettings, BoardSetup, Config, Frame, NamedQuery, ProjectView } from './types.ts'

const CARD_FIELDS = ['priority', 'points', 'start', 'due', 'parent', 'labels', 'age', 'updated', 'components', 'versions', 'sprint', 'team', 'reporter'] as const
const MOST_OWN = 3
const SIGNALS = ['red', 'orange', 'amber', 'green', 'teal', 'blue', 'indigo', 'violet', 'pink', 'gray'] as const
const MOST_QUERIES = 10

type QueriesProps = { title: string; hint: string; queries: NamedQuery[]; coloured?: boolean; onSave: (queries: NamedQuery[]) => Promise<boolean> }

function Queries({ title, hint, queries, coloured = false, onSave }: QueriesProps) {
  const t = useText()
  const fresh: NamedQuery = { name: '', query: '', ...(coloured ? { signal: SIGNALS[queries.length % SIGNALS.length]! } : {}) }
  const [draft, setDraft] = useState(fresh)
  const columns = coloured ? 2 : 3
  const colour = (entry: NamedQuery, onChange: (signal: string) => void) => (coloured ? <Select label={t('prj.board.colour')} value={entry.signal ?? 'gray'} options={SIGNALS.map((value) => ({ value, label: t(`prj.colour.${value}`), mark: { kind: 'chip', label: ' ', signal: value } as const }))} onChange={onChange} /> : null)
  const replace = (at: number, changes: Partial<NamedQuery>) => void onSave(queries.map((entry, index) => (index === at ? { ...entry, ...changes } : entry)))
  const raise = (at: number) => void onSave(queries.map((entry, index) => (index === at - 1 ? queries[at]! : index === at ? queries[at - 1]! : entry)))
  const add = async () => {
    if (await onSave([...queries, draft])) setDraft(fresh)
  }
  return (
    <Section title={title} hint={hint}>
      <Stack gap={2}>
        {queries.map((entry, at) => (
          <Stack key={`${at}${entry.name}`} gap={2} columns={columns}>
            <TextField label={t('prj.board.queryName')} maxLength={60} value={entry.name} onCommit={(name) => replace(at, { name })} />
            <TextField label={t('prj.board.query')} maxLength={2000} value={entry.query} onCommit={(query) => replace(at, { query })} />
            {colour(entry, (signal) => replace(at, { signal }))}
            <Row gap={2}>
              <Button variant="text" disabled={at === 0} onPress={() => raise(at)}>{t('prj.board.up')}</Button>
              <IconButton icon="trash" label={`${t('prj.delete')}: ${entry.name}`} onPress={() => void onSave(queries.filter((_, index) => index !== at))} />
            </Row>
          </Stack>
        ))}
        {queries.length < MOST_QUERIES ? (
          <Stack gap={2} columns={columns}>
            <TextField label={t('prj.board.queryName')} maxLength={60} value={draft.name} onChange={(name) => setDraft({ ...draft, name })} />
            <TextField label={t('prj.board.query')} maxLength={2000} value={draft.query} onChange={(query) => setDraft({ ...draft, query })} />
            {colour(draft, (signal) => setDraft({ ...draft, signal }))}
            <Row gap={2}><Button variant="outlined" disabled={draft.name.trim() === '' || draft.query.trim() === ''} onPress={() => void add()}>{t('prj.add')}</Button></Row>
          </Stack>
        ) : null}
      </Stack>
    </Section>
  )
}

function laned(swimlane: string, lanes: NamedQuery[]): string {
  if (lanes.length === 0) return swimlane === 'query' ? 'none' : swimlane
  return swimlane === 'none' ? 'query' : swimlane
}

type Save = (changes: Partial<Omit<BoardSetup, 'settings'>>, settings?: Partial<BoardSettings>) => Promise<boolean>

function General({ board, save }: { board: BoardSetup; save: Save }) {
  const t = useText()
  return (
    <Section title={t('prj.board.general')}>
      <Stack gap={3}>
        <TextField label={t('prj.board.name')} maxLength={80} value={board.name} onCommit={(name) => void save({ name })} />
        <Select label={t('prj.board.kind')} value={board.kind} options={['kanban', 'scrum'].map((value) => ({ value, label: t(`prj.board.kind.${value}`) }))} onChange={(kind) => void save({ kind })} />
        <TextField label={t('prj.board.filter')} hint={t('prj.board.filterHint')} maxLength={2000} value={board.query} onCommit={(query) => void save({ query })} />
        <Switch label={t('prj.board.everywhere')} checked={board.settings.everywhere} onChange={(everywhere) => void save({}, { everywhere })} />
      </Stack>
    </Section>
  )
}

function Cards({ board, config, save }: { board: BoardSetup; config: Config; save: Save }) {
  const t = useText()
  const { cardFields, swimlane } = board.settings
  const offered = CARD_FIELDS.filter((field) => field !== 'points' || board.kind === 'scrum')
  const hidden = cardFields.filter((field) => field === 'points' && board.kind !== 'scrum')
  const own = config.fields.map(({ name }) => ownColumn(name))
  const ordered = (wanted: string[]) => [...CARD_FIELDS.filter((field) => wanted.includes(field)), ...wanted.filter((field) => own.includes(field)).slice(0, MOST_OWN)]
  return (
    <Section title={t('prj.board.look')}>
      <Stack gap={3}>
        <Several label={t('prj.board.cardFields')} values={cardFields.filter((field) => (isOwn(field) ? own.includes(field) : !hidden.includes(field)))} options={[...offered.map((value) => ({ value, label: t(`prj.card.${value}`) })), ...own.map((value) => ({ value, label: nameOf(value) }))]} onChange={(wanted) => save({}, { cardFields: ordered([...wanted, ...hidden]) })} />
        {own.length > MOST_OWN ? <Text tone="muted" size="small">{t('prj.card.mostOwn')}</Text> : null}
        <Select label={t('prj.board.swimlane')} value={swimlane} options={GROUPS.filter((value) => value !== 'query' || board.settings.lanes.length > 0).map((value) => ({ value, label: t(`prj.group.${value}`) }))} onChange={(next) => void save({}, { swimlane: next })} />
        <Select label={t('prj.board.colourBy')} value={board.settings.colourBy} options={COLOURS.map((value) => ({ value, label: t(value === 'none' ? 'prj.board.colourNone' : `prj.group.${value}`) }))} onChange={(colourBy) => void save({}, { colourBy })} />
      </Stack>
    </Section>
  )
}

type SetupProps = { frame: Frame; project: ProjectView; config: Config; board: BoardSetup; isMain: boolean }

export function ProjectBoardSetup({ frame, project, config, board, isMain }: SetupProps) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const path = `/${project.key}/boards/${board.id}` as const
  const back = get(path)
  const shown = boardAddress(project.key, isMain ? {} : { board: board.id })
  const save: Save = (changes, settings = {}) => act('put', put(path), { board: { ...board, ...changes, settings: { ...board.settings, ...settings } }, back })
  const change = (wanted: object) => act('post', post(`/${project.key}/config`), { change: { ...wanted, board: board.id }, back })
  return (
    <Shell frame={frame} title={`${t('prj.board.configure')}: ${board.name}`} active="board" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="board" back={back} />
      <Stack gap={6}>
        <Row gap={2} align="between">
          <Text size="large">{board.name}</Text>
          <Row gap={2}>
            {isMain ? null : <Button variant="text" onPress={() => void visit('delete', remove(path), { back: get(`/${project.key}/board`) })}>{t('prj.board.remove')}</Button>}
            <Button variant="filled" onPress={() => void visit('get', shown)}>{t('prj.board.show')}</Button>
          </Row>
        </Row>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        <General board={board} save={save} />
        <Columns config={config} change={change} partial={!isMain} />
        <Cards board={board} config={config} save={save} />
        <Queries title={t('prj.board.lanes')} hint={t('prj.board.lanesHint')} queries={board.settings.lanes} onSave={(lanes) => save({}, { lanes, swimlane: laned(board.settings.swimlane, lanes) })} />
        {board.settings.colourBy === 'query' ? <Queries title={t('prj.board.colours')} hint={t('prj.board.coloursHint')} coloured queries={board.settings.colours} onSave={(colours) => save({}, { colours })} /> : null}
        <Queries title={t('prj.board.quick')} hint={t('prj.board.quickHint')} queries={board.settings.quickFilters} onSave={(quickFilters) => save({}, { quickFilters })} />
      </Stack>
    </Shell>
  )
}
