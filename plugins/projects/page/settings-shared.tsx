import { Button, Row, Section, Select, Stack, Text, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { get } from './generated.ts'
import { useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import type { ProjectView, Shared } from './types.ts'

type SharingProps = Pick<SettingsProps, 'project' | 'projects' | 'shared' | 'change'>

export function sharedOptions(projects: ProjectView[], own: string) {
  return projects.filter((entry) => !entry.archived && entry.key !== own).map((entry) => ({ value: entry.key, label: `${entry.name} (${entry.key})` }))
}

function followers(shared: Shared, t: ReturnType<typeof useText>): string {
  const names = shared.hidden === 0 ? shared.with : [...shared.with, t('prj.shared.more', { count: shared.hidden })]
  return names.join(', ')
}

export function Sharing({ project, projects, shared, change }: SharingProps) {
  const t = useText()
  const [source, setSource] = useState('')
  const used = followers(shared, t)
  if (used !== '') return <Section title={t('prj.shared.title')}><Text>{t('prj.shared.usedBy', { projects: used })}</Text></Section>
  if (shared.from !== null) return <Section title={t('prj.shared.title')}><Notice shared={shared} change={change} /></Section>
  const options = sharedOptions(projects, project.key)
  if (options.length === 0) return null
  return (
    <Section title={t('prj.shared.title')} hint={t('prj.shared.hint')}>
      <Stack gap={2}>
        <Select label={t('prj.shared.from')} search value={source} options={[{ value: '', label: t('prj.shared.own') }, ...options]} onChange={setSource} />
        {source === '' ? null : <Row gap={2}><Button variant="outlined" onPress={() => void change({ action: 'follow', project: source })}>{t('prj.shared.use')}</Button></Row>}
      </Stack>
    </Section>
  )
}

export function Notice({ shared, change }: Pick<SettingsProps, 'shared' | 'change'>) {
  const t = useText()
  const visit = useTurn()
  return (
    <Stack gap={3}>
      <Text>{t('prj.shared.source', { project: shared.from || t('prj.shared.another') })}</Text>
      <Row gap={2} wrap>
        {shared.key === null ? null : <Button variant="outlined" onPress={() => void visit('get', get(`/${shared.key}/settings`))}>{t('prj.shared.open', { project: shared.from ?? '' })}</Button>}
        <Button variant="outlined" onPress={() => void change({ action: 'follow', project: null })}>{t('prj.shared.leave')}</Button>
      </Row>
    </Stack>
  )
}

export function UsedBy({ shared }: { shared: Shared }) {
  const t = useText()
  const used = followers(shared, t)
  return used === '' ? null : <Text tone="muted">{t('prj.shared.also', { projects: used })}</Text>
}
