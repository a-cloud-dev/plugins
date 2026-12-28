import { Dialog, List, ListItem, Section, Text, useT } from '@a-cloud/ui'
import { allGroups, shownKeys } from '../shared/keyList.ts'

export function Shortcuts({ calendar, onClose }: { calendar: boolean; onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('keys.title')} open onClose={onClose}>
      <Text tone="muted" size="small">{t('keys.about')}</Text>
      {allGroups(calendar).map(([title, keys]) => (
        <Section key={title} title={t(title)}>
          <List label={t(title)}>
            {shownKeys(keys).map(([pressed, label]) => <ListItem key={label} title={t(label)} trailing={[{ kind: 'tag', label: pressed }]} />)}
          </List>
        </Section>
      ))}
    </Dialog>
  )
}
