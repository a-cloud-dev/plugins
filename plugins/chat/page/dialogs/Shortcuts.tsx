import { Dialog, List, ListItem, Text, useT } from '@a-cloud/ui'

const KEYS: [string, string][] = [
  ['K', 'keys.jump'],
  ['C', 'message.new'],
  ['/', 'nav.search'],
  ['N', 'keys.nextUnread'],
  ['J', 'keys.next'],
  ['H', 'keys.previous'],
  ['M', 'keys.write'],
  ['Esc', 'keys.read'],
  ['Y', 'status.set'],
  ['G U', 'nav.unreads'],
  ['G T', 'nav.threads'],
  ['G A', 'nav.activity'],
  ['G L', 'nav.later'],
  ['G C', 'nav.browse'],
  ['Enter', 'keys.send'],
  ['Ctrl/⌘ Enter', 'keys.sendLong'],
]

export function Shortcuts({ onClose }: { onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('keys.title')} open onClose={onClose}>
      <Text tone="muted" size="small">{t('keys.about')}</Text>
      <List label={t('keys.title')}>
        {KEYS.map(([keys, label]) => <ListItem key={keys} title={t(label)} trailing={[{ kind: 'tag', label: keys }]} />)}
      </List>
    </Dialog>
  )
}
