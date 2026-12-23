import { AppHeader, Button, Empty, Form, List, ListItem, Switch, TextField, useState, type Mark } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { CreateProject } from './create-project.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { get, put } from './generated.ts'
import { usePlural, useText } from './model.ts'
import { projectHome } from './nav.ts'
import { Shell } from './shell.tsx'
import type { Frame, ProjectView } from './types.ts'

type DirectoryProps = { frame: Frame; found: ProjectView[]; q: string; archived: boolean }

function addressOf(q: string, archived: boolean): string {
  const query = [q === '' ? '' : `q=${encodeURIComponent(q)}`, archived ? 'archived=true' : ''].filter(Boolean).join('&')
  return query === '' ? '/directory' : `/directory?${query}`
}

export function Directory({ frame, found, q, archived }: DirectoryProps) {
  const t = useText()
  const plural = usePlural()
  const visit = useTurn()
  const [text, setText] = useState(q)
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [adding, setAdding] = useState(false)
  const load = (words: string, old: boolean) => void visit('get', addressOf(words, old))
  const star = (project: ProjectView) => void visit('put', put(`/projects/${project.key}/star`), { starred: !project.starred, back: addressOf(q, archived) })
  const trailing = (project: ProjectView): Mark[] => (project.archived ? [{ kind: 'chip', label: t('prj.project.archived') }] : [])
  const kind = (project: ProjectView) => t(project.kind === 'scrum' ? 'prj.kind.scrum' : 'prj.kind.kanban')
  return (
    <Shell frame={frame} title={t('prj.nav.projects')} active="directory" back={get('/directory')} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.projects')}>
        <Button variant="filled" onPress={() => setAdding(true)}>{t('prj.project.create')}</Button>
      </AppHeader>
      <Form label={t('prj.directory.search')} onSubmit={() => load(text, archived)}>
        <TextField label={t('prj.directory.search')} value={text} onChange={setText} />
      </Form>
      <Switch label={t('prj.directory.archived')} checked={archived} onChange={(old) => load(text, old)} />
      {found.length === 0 ? (
        <Empty icon="folder" title={t('prj.directory.empty')} body={t('prj.directory.emptyBody')}>
          <Button variant="filled" onPress={() => setAdding(true)}>{t('prj.project.create')}</Button>
        </Empty>
      ) : null}
      <List label={t('prj.nav.projects')}>
        {found.map((project) => (
          <ListItem
            key={project.id}
            title={project.name}
            description={`${project.key} · ${kind(project)} · ${project.leadName ?? t('prj.unassigned')}`}
            meta={plural('prj.directory.open', project.openIssues ?? 0)}
            leading={[{ kind: 'avatar', name: project.name, colour: project.color, square: true }]}
            trailing={trailing(project)}
            to={projectHome(project)}
            actions={[{ id: 'star', icon: 'star', label: `${t(project.starred ? 'prj.unstar' : 'prj.star')}: ${project.name}`, pressed: project.starred }]}
            onAction={() => star(project)}
          />
        ))}
      </List>
      <CreateProject projects={frame.projects} open={adding} onClose={() => setAdding(false)} />
    </Shell>
  )
}
