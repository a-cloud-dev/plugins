import { useShared } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { get } from './generated.ts'
import { useText } from './model.ts'
import { projectHome } from './nav.ts'
import { NAMED, offered } from './offers.ts'
import type { Frame } from './types.ts'

export type Command = { id: string; label: string }

const LONGEST = 200

export function useCommands(frame: Frame, onCreate: () => void): { commands: () => Command[]; run: (id: string) => void } {
  const t = useText()
  const visit = useTurn()
  useShared<string>(NAMED, '')
  const places: Record<string, () => void> = {
    create: onCreate,
    work: () => void visit('get', get('/')),
    search: () => void visit('get', get('/search')),
    dashboard: () => void visit('get', get('/dashboard')),
    directory: () => void visit('get', get('/directory')),
  }
  const commands = () => [
    ...offered().map(({ id, label }) => ({ id: `here:${id}`, label })),
    { id: 'create', label: t('prj.issue.create') },
    { id: 'work', label: t('prj.nav.work') },
    { id: 'search', label: t('prj.nav.search') },
    { id: 'dashboard', label: t('prj.nav.dashboard') },
    { id: 'directory', label: t('prj.nav.allProjects') },
    ...frame.projects.slice(0, 150).map((project) => ({ id: `project:${project.key}`, label: `${project.name} (${project.key})` })),
    ...frame.filters.slice(0, 80).map((filter) => ({ id: `filter:${filter.id}`, label: `${t('prj.nav.filters')}: ${filter.name}`.slice(0, LONGEST) })),
  ]
  const run = (id: string) => {
    const offer = offered().find((entry) => id === `here:${entry.id}`)
    if (offer) return offer.run()
    const project = frame.projects.find((entry) => id === `project:${entry.key}`)
    const filter = frame.filters.find((entry) => id === `filter:${entry.id}`)
    if (project) return void visit('get', projectHome(project))
    if (filter) return void visit('get', listAddress('/search', { q: filter.query }))
    places[id]?.()
  }
  return { commands, run }
}
