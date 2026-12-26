import { List, Section } from '@a-cloud/ui'
import { NO_EPIC } from './backlog-filters.tsx'
import { ListItem } from './fitting.tsx'
import { labelSignal, useText } from './model.ts'
import type { EpicName } from './types.ts'

type EpicPanelProps = { epics: EpicName[]; chosen: string; canEdit: boolean; onChoose: (epic: string) => void; onCreate: () => void }

export function EpicPanel({ epics, chosen, canEdit, onChoose, onCreate }: EpicPanelProps) {
  const t = useText()
  const choose = (id: string) => onChoose(id === chosen ? '' : id)
  return (
    <Section title={t('prj.backlog.epics')} {...(canEdit ? { actions: [{ id: 'create', label: t('prj.roadmap.create') }], onAction: onCreate } : {})}>
      <List label={t('prj.backlog.epics')}>
        <ListItem title={t('prj.group.noEpic')} selected={chosen === NO_EPIC} onPress={() => choose(NO_EPIC)} />
        {epics.map(({ id, key, summary, total, done }) => (
          <ListItem key={id} title={summary} description={`${key} · ${t('prj.release.progress', { done, total })}`} selected={chosen === String(id)} leading={[{ kind: 'icon', icon: 'bolt', label: key, signal: labelSignal(key) }]} onPress={() => choose(String(id))} />
        ))}
      </List>
    </Section>
  )
}
