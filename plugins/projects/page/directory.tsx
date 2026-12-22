import { AppHeader, Button, Checkbox, Form, List, ListItem, TextField, useState, useVisit, type Mark } from '@a-cloud/ui'
import { CreateProject } from './create-project.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { get } from './generated.ts'
import { usePlural, useText } from './model.ts'
import { projectHome, Shell } from './shell.tsx'
import type { Frame, ProjectView } from './types.ts'

type DirectoryProps = { frame: Frame; found: ProjectView[]; q: string; archived: boolean }

function addressOf(q: string, archived: boolean): string {
  const query = [q === '' ? '' : `q=${encodeURIComponent(q)}`, archived ? 'archived=true' : ''].filter(Boolean).join('&')
  return query === '' ? '/directory' : `/directory?${query}`
}

export function Directory({ frame, found, q, archived }: DirectoryProps) {
  const t = useText()
  const plural = usePlural()
  const visit = useVisit()
  const [text, setText] = useState(q)
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [adding, setAdding] = useState(false)
  const load = (words: string, old: boolean) => void visit('get', addressOf(words, old))
  const starMark = (project: ProjectView): Mark[] => (project.starred ? [{ kind: 'icon', icon: 'star', label: t('prj.star'), signal: 'amber' }] : [])
  const trailing = (project: ProjectView): Mark[] => [...starMark(project), ...(project.archived ? [{ kind: 'chip', label: t('prj.project.archived') } as const] : [])]
  const kind = (project: ProjectView) => t(project.kind === 'scrum' ? 'prj.kind.scrum' : 'prj.kind.kanban')
  return (
    <Shell frame={frame} title={t('prj.nav.projects')} active="directory" back={get('/directory')} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.projects')}>
        <Button variant="filled" onPress={() => setAdding(true)}>{t('prj.project.create')}</Button>
      </AppHeader>
      <Form label={t('prj.directory.search')} onSubmit={() => load(text, archived)}>
        <TextField label={t('prj.directory.search')} value={text} onChange={setText} />
      </Form>
      <Checkbox label={t('prj.directory.archived')} checked={archived} onChange={(old) => load(text, old)} />
      <List label={t('prj.nav.projects')} empty={`${t('prj.directory.empty')}. ${t('prj.directory.emptyBody')}`}>
        {found.map((project) => (
          <ListItem
            key={project.id}
            title={project.name}
            description={`${project.key} · ${kind(project)} · ${project.leadName ?? t('prj.unassigned')}`}
            meta={plural('prj.directory.open', project.openIssues)}
            leading={[{ kind: 'avatar', name: project.name, colour: project.color, square: true }]}
            trailing={trailing(project)}
            to={projectHome(project)}
          />
        ))}
      </List>
      <CreateProject open={adding} onClose={() => setAdding(false)} />
    </Shell>
  )
}
