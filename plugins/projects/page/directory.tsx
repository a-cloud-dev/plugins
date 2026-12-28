import { AppHeader, Button, Empty, List, Section, Switch, useNarrow, useState, type Mark } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { CreateProject } from './create-project.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { ListItem } from './fitting.tsx'
import { get, put } from './generated.ts'
import { HeadActions } from './head-actions.tsx'
import { isWritable, usePlural, useText } from './model.ts'
import { projectHome } from './nav.ts'
import { Shell } from './shell.tsx'
import type { Frame, OfferedForm, ProjectView } from './types.ts'

type DirectoryProps = { frame: Frame; found: ProjectView[]; forms: OfferedForm[]; q: string; archived: boolean }

function addressOf(q: string, archived: boolean): string {
  const query = [q === '' ? '' : `q=${encodeURIComponent(q)}`, archived ? 'archived=true' : ''].filter(Boolean).join('&')
  return query === '' ? '/directory' : `/directory?${query}`
}

export function Directory({ frame, found, forms, q, archived }: DirectoryProps) {
  const t = useText()
  const plural = usePlural()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const isNarrow = useNarrow()
  const [adding, setAdding] = useState(false)
  const load = (words: string, old: boolean) => void visit('get', addressOf(words, old))
  const finding = { placeholder: t('prj.directory.search'), value: q, onType: (words: string) => load(words, archived), onEnter: (words: string) => load(words, archived) }
  const star = (project: ProjectView) => void visit('put', put(`/projects/${project.key}/star`), { starred: !project.starred, back: addressOf(q, archived) })
  const trailing = (project: ProjectView): Mark[] => (project.archived ? [{ kind: 'chip', label: t('prj.project.archived') }] : [])
  const kind = (project: ProjectView) => t(project.kind === 'scrum' ? 'prj.kind.scrum' : 'prj.kind.kanban')
  const line = (project: ProjectView) => [project.key, kind(project), plural('prj.directory.open', project.openIssues ?? 0), ...(isNarrow || !project.leadName ? [] : [project.leadName])].join(' · ')
  return (
    <Shell frame={frame} title={t('prj.nav.projects')} active="directory" back={get('/directory')} finding={finding} creating={creating} onCreating={setCreating}>
      <AppHeader title={t('prj.nav.projects')}>
        <HeadActions>
          <Button variant="filled" onPress={() => setAdding(true)}>{t('prj.project.create')}</Button>
        </HeadActions>
      </AppHeader>
      <Switch label={t('prj.directory.archived')} checked={archived} onChange={(old) => load(q, old)} />
      {found.length === 0 ? (
        <Empty icon="folder" title={t('prj.directory.empty')} body={t('prj.directory.emptyBody')}>
          <Button variant="filled" onPress={() => setAdding(true)}>{t('prj.project.create')}</Button>
          {frame.projects.some(isWritable) ? null : <Button variant="outlined" onPress={() => setCreating({ examples: true })}>{t('prj.project.examples')}</Button>}
        </Empty>
      ) : null}
      <List label={t('prj.nav.projects')}>
        {found.map((project) => (
          <ListItem
            key={project.id}
            title={project.name}
            description={line(project)}
            leading={[{ kind: 'avatar', name: project.name, colour: project.color, square: true }]}
            trailing={trailing(project)}
            to={projectHome(project)}
            actions={[{ id: 'star', icon: 'star', label: `${t(project.starred ? 'prj.unstar' : 'prj.star')}: ${project.name}`, pressed: project.starred }]}
            onAction={() => star(project)}
          />
        ))}
      </List>
      {forms.length === 0 || archived ? null : (
        <Section title={t('prj.settings.forms')} hint={t('prj.form.listHint')}>
          <List label={t('prj.settings.forms')}>
            {forms.map((form) => <ListItem key={form.id} title={form.name} description={form.project} leading={[{ kind: 'avatar', name: form.project, colour: form.color, square: true }]} to={get(`/forms/${form.id}`)} />)}
          </List>
        </Section>
      )}
      <CreateProject projects={frame.projects} open={adding} onClose={() => setAdding(false)} />
    </Shell>
  )
}
