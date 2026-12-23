import { CommandPicker, useState } from '@a-cloud/ui'
import { Key } from './key.tsx'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { get } from './generated.ts'
import { useText } from './model.ts'
import { projectHome } from './nav.ts'
import { offered } from './offers.ts'
import type { Frame } from './types.ts'

export function CommandMenu({ frame, onCreate }: { frame: Frame; onCreate: () => void }) {
  const t = useText()
  const visit = useTurn()
  const [open, setOpen] = useState(false)
  const places: Record<string, () => void> = {
    create: onCreate,
    work: () => void visit('get', get('/')),
    search: () => void visit('get', get('/search')),
    dashboard: () => void visit('get', get('/dashboard')),
    directory: () => void visit('get', get('/directory')),
  }
  const here = open ? offered() : []
  const options = [
    ...here.map(({ id, label }) => ({ id: `here:${id}`, label })),
    { id: 'create', label: t('prj.issue.create') },
    { id: 'work', label: t('prj.nav.work') },
    { id: 'search', label: t('prj.nav.search') },
    { id: 'dashboard', label: t('prj.nav.dashboard') },
    { id: 'directory', label: t('prj.nav.allProjects') },
    ...frame.projects.slice(0, 300).map((project) => ({ id: `project:${project.key}`, label: `${project.name} (${project.key})` })),
    ...frame.filters.slice(0, 150).map((filter) => ({ id: `filter:${filter.id}`, label: `${t('prj.nav.filters')}: ${filter.name}` })),
  ]
  const choose = (id: string) => {
    setOpen(false)
    const offer = here.find((entry) => id === `here:${entry.id}`)
    if (offer) return offer.run()
    const project = frame.projects.find((entry) => id === `project:${entry.key}`)
    const filter = frame.filters.find((entry) => id === `filter:${entry.id}`)
    if (project) return void visit('get', projectHome(project))
    if (filter) return void visit('get', listAddress('/search', { q: filter.query }))
    places[id]?.()
  }
  return (
    <>
      <Key keys="." label={t('prj.command.title')} onPress={() => setOpen(true)} />
      <CommandPicker label={t('prj.command.title')} open={open} placeholder={t('prj.command.placeholder')} empty={t('prj.command.empty')} options={options} onChoose={choose} onClose={() => setOpen(false)} />
    </>
  )
}
