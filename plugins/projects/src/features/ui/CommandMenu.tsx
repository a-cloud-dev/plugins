import type { ProjectView } from '@/types/api'
import { Dialog } from '@/ui/Dialog'
import { CommandPicker } from '@/ui/kit'
import { useProjectsT } from '../messages'
import { goTo } from '../model/nav'
import { openCreate } from '../state/create'
import { projectHome } from './Nav'
import { Icon } from '@/ui/Icon'
import { KeyboardIcon } from 'lucide-react'

export function CommandMenu({ projects, onClose }: { projects: ProjectView[]; onClose: () => void }) {
  const t = useProjectsT()
  const fixed = [
    { id: 'create', label: t('prj.issue.create') },
    { id: 'work', label: t('prj.nav.work') },
    { id: 'search', label: t('prj.nav.search') },
    { id: 'notifications', label: t('prj.nav.notifications') },
    { id: 'directory', label: t('prj.nav.allProjects') },
  ]
  const options = [...fixed, ...projects.map((project) => ({ id: `project:${project.key}`, label: project.name }))]
  const pick = (id: string) => {
    onClose()
    if (id === 'create') openCreate()
    else if (id === 'work') goTo('/projects')
    else if (id === 'search') goTo('/projects/search')
    else if (id === 'notifications') goTo('/projects/notifications')
    else if (id === 'directory') goTo('/projects/directory')
    else {
      const project = projects.find((entry) => `project:${entry.key}` === id)
      if (project) goTo(projectHome(project))
    }
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={t('prj.command.title')} width={480}>
      <CommandPicker options={options} label={t('prj.command.title')} placeholder={t('prj.command.placeholder')} emptyText={t('prj.command.empty')} icon={<Icon icon={KeyboardIcon} size={20} />} onPick={pick} />
    </Dialog>
  )
}
