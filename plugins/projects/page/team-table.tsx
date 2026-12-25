import { List, Section, useNarrow, type ComponentProps } from '@a-cloud/ui'
import { ListItem, Table } from './fitting.tsx'
import { shortDate, useText, decimal } from './model.ts'
import type { Load } from './team-load.ts'
import type { PlanData, Team } from './types.ts'

const NOBODY = 'none'
const LITTLE = 0.05

type Line = ComponentProps<'Table'>['rows'][number]
type Cell = Line['cells'][number]

type LoadProps = { plan: PlanData; loads: Load[]; weeks: string[]; onOpen: (team: Team) => void; onAdd: () => void }

const namesOf = (team: Team) => team.people.map((person) => person.name).filter(Boolean).join(', ').slice(0, 200)

export function LoadTable({ plan, loads, weeks, onOpen, onAdd }: LoadProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const plain = (points: number) => (points < LITTLE ? '–' : decimal(Math.round(points * 10) / 10, t))
  const words = (points: number, pace: number | null) => (points < LITTLE || pace === null ? plain(points) : t('prj.team.of', { points: plain(points), pace: plain(pace) }))
  const isOver = (points: number, pace: number | null) => pace !== null && points > pace + LITTLE
  const cell = (points: number, pace: number | null): Cell => (isOver(points, pace) ? { kind: 'chip', label: words(points, pace), signal: 'red' } : words(points, pace))
  const line = (id: string, title: Cell, pace: number | null, load: Load | undefined): Line => ({
    id,
    cells: [title, ...weeks.map((_, n) => cell(load?.weeks[n] ?? 0, pace)), plain(load?.later ?? 0), plain(load?.undated ?? 0)],
  })
  const loadOf = (team: number | null) => loads.find((load) => load.team === team)
  const free = loadOf(null)
  const press = (id: string) => {
    const team = plan.teams.find((entry) => String(entry.id) === id)
    if (team?.mine) onOpen(team)
  }
  const inWeek = (n: number) => t('prj.team.week', { day: shortDate(weeks[n] ?? '', t) })
  const told = (team: Team) => weeks.slice(0, 2).map((_, n) => `${inWeek(n)}: ${words(loadOf(team.id)?.weeks[n] ?? 0, team.pace)}`).join(' · ')
  const isFull = (team: Team) => weeks.slice(0, 2).some((_, n) => isOver(loadOf(team.id)?.weeks[n] ?? 0, team.pace))
  const columns = [
    { key: 'team', title: t('prj.field.team'), grow: true },
    ...weeks.map((day, n) => ({ key: day, title: inWeek(n), align: 'end' as const, hideOnNarrow: n > 1 })),
    { key: 'later', title: t('prj.team.later'), align: 'end' as const, hideOnNarrow: true },
    { key: 'undated', title: t('prj.team.undated'), align: 'end' as const, hideOnNarrow: true },
  ]
  return (
    <Section title={t('prj.team.load')} hint={t('prj.team.hint')} actions={[{ id: 'new', label: t('prj.team.new') }]} onAction={onAdd}>
      {isNarrow ? (
        <List label={t('prj.team.load')}>
          {plan.teams.map((team) => <ListItem key={team.id} title={team.name} description={told(team)} trailing={isFull(team) ? [{ kind: 'chip', label: t('prj.team.full'), signal: 'red' }] : []} onPress={() => press(String(team.id))} />)}
        </List>
      ) : (
        <Table label={t('prj.team.load')} columns={columns} rows={[...plan.teams.map((team) => line(String(team.id), { text: team.name, below: namesOf(team) }, team.pace, loadOf(team.id))), ...(free ? [line(NOBODY, t('prj.team.none'), null, free)] : [])]} onPress={press} />
      )}
    </Section>
  )
}
