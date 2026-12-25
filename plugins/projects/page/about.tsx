import { List, Section, Stack, Text, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { ListItem } from './fitting.tsx'
import { get } from './generated.ts'
import { ROLE, useText } from './model.ts'
import type { Colleague, ProjectView } from './types.ts'

const MOST = 6
const RANK = ['admin', 'member', 'viewer']

type AboutProps = { project: ProjectView; crew: Colleague[]; onOpen: (q: string) => void }

export function About({ project, crew, onOpen }: AboutProps) {
  const t = useText()
  const visit = useTurn()
  const [isWhole, setWhole] = useState(false)
  const isAdmin = project.role >= ROLE.admin && !project.archived
  const leads = (person: Colleague) => person.id === project.leadId
  const place = (person: Colleague) => (leads(person) ? -1 : RANK.indexOf(person.role))
  const sorted = [...crew].sort((a, b) => place(a) - place(b))
  const shown = isWhole ? sorted : sorted.slice(0, MOST)
  const edit = { actions: [{ id: 'edit', label: t('prj.edit') }], onAction: () => void visit('get', get(`/${project.key}/settings`)) }
  return (
    <Section title={t('prj.about.title')} {...(isAdmin ? edit : {})}>
      <Stack gap={3}>
        {project.description.trim() === '' ? null : <Text>{project.description}</Text>}
        {project.description.trim() === '' && isAdmin ? <Text tone="muted">{t('prj.about.missing')}</Text> : null}
        <List label={t('prj.about.people')}>
          {shown.map((person) => (
            <ListItem key={person.id} title={person.name} meta={t(leads(person) ? 'prj.project.lead' : `prj.role.${person.role}`)} leading={[{ kind: 'avatar', name: person.name }]} onPress={() => onOpen(`assignee = "${person.name.replaceAll('"', '')}" AND resolved is empty`)} />
          ))}
          {sorted.length > shown.length ? <ListItem title={t('prj.about.all', { n: sorted.length })} onPress={() => setWhole(true)} /> : null}
        </List>
      </Stack>
    </Section>
  )
}
