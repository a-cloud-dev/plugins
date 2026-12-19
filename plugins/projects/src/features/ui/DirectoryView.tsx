import { useRef, useState } from 'react'
import { Link, router } from '@inertiajs/react'
import type { ProjectView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { Switch } from '@/ui/Fields'
import { Page } from '@/ui/Page'
import { Item, List } from '@/ui/List'
import { SearchField, StatusChip } from '@/ui/kit'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'
import { projectHome } from './Nav'
import { ProjectAvatar } from './ProjectAvatar'
import { ProjectDialog } from './ProjectDialog'
import { FolderIcon, PlusIcon, StarIcon } from 'lucide-react'

export function DirectoryView({ projects, query, archived }: { projects: ProjectView[]; query: string; archived: boolean }) {
  const t = useProjectsT()
  const [creating, setCreating] = useState(false)
  const field = useRef<HTMLInputElement>(null)
  const visit = (q: string, withArchived: boolean) => router.visit(`/projects/directory?${new URLSearchParams({ ...(q ? { q } : {}), ...(withArchived ? { archived: 'true' } : {}) })}`, { preserveState: true, replace: true })
  const create = <Button variant="filled" icon={PlusIcon} onClick={() => setCreating(true)}>{t('prj.project.create')}</Button>
  return (
    <Page title={t('prj.nav.projects')} actions={<><Switch label={t('prj.directory.archived')} checked={archived} onChange={(on) => visit(query, on)} />{create}</>}>
      <div className="grid gap-4">
        <div className="max-w-120">
          <SearchField key={query} label={t('prj.directory.search')} placeholder={t('prj.directory.search')} defaultValue={query} inputRef={field} onSubmit={() => visit(field.current?.value ?? '', archived)} />
        </div>
        {projects.length === 0 ? (
          <Empty icon={FolderIcon} title={t('prj.directory.empty')} body={t('prj.directory.emptyBody')} action={create} />
        ) : (
          <List label={t('prj.nav.projects')}>
            {projects.map((project) => (
              <Item key={project.id} className="min-h-14 py-2">
                <ProjectAvatar name={project.name} color={project.color} size={32} />
                <Link href={projectHome(project)} className="no-underline text-foreground min-w-0 flex-1 rounded-sm outline-none focus-visible:ring-2 focus-visible:ring-ring/40">
                  <span className="block truncate font-medium">{project.name}</span>
                  <span className="block truncate text-sm text-muted-foreground">{project.key} · {t.by(`prj.kind.${project.kind}`)} · {project.leadName ?? t('prj.unassigned')}</span>
                </Link>
                {project.archived ? <StatusChip label={t('prj.project.archived')} /> : null}
                <span className="text-sm text-muted-foreground">{t.plural('prj.directory.open', project.openIssues)}</span>
                <IconButton small icon={StarIcon} filled={project.starred} label={project.starred ? t('prj.unstar') : t('prj.star')} onClick={() => void act(() => projectsApi.star(project.id, !project.starred))} />
              </Item>
            ))}
          </List>
        )}
      </div>
      {creating ? <ProjectDialog onClose={() => setCreating(false)} /> : null}
    </Page>
  )
}
