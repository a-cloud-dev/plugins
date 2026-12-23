import { Dialog, List, ListItem, Section, Text, useT } from '@a-cloud/ui'

const EVERYWHERE: [string, string][] = [
  ['Ctrl/⌘ J', 'keys.jump'],
  ['Alt ↑', 'keys.previous'],
  ['Alt ↓', 'keys.next'],
  ['Alt ⇧ ↓', 'keys.nextUnread'],
  ['Esc', 'keys.read'],
  ['Ctrl/⌘ ⇧ K', 'message.new'],
  ['Ctrl/⌘ ⇧ A', 'nav.unreads'],
  ['Ctrl/⌘ ⇧ M', 'nav.activity'],
  ['Ctrl/⌘ ⇧ S', 'nav.later'],
  ['Ctrl/⌘ ⇧ L', 'nav.browse'],
  ['Ctrl/⌘ ⇧ Y', 'status.set'],
  ['Ctrl/⌘ F', 'keys.searchHere'],
  ['Ctrl/⌘ .', 'keys.details'],
  ['/', 'nav.search'],
  ['G T', 'nav.threads'],
]
const WRITING: [string, string][] = [
  ['Enter', 'keys.send'],
  ['⇧ Enter', 'keys.line'],
  ['↑', 'keys.editLast'],
  ['Ctrl/⌘ B', 'write.bold'],
  ['Ctrl/⌘ I', 'write.italic'],
  ['Ctrl/⌘ E', 'write.code'],
]
const MESSAGE: [string, string][] = [
  ['T', 'thread.answer'],
  ['R', 'react.more'],
  ['E', 'message.edit'],
  ['F', 'forward'],
  ['A', 'save.do'],
  ['M', 'remind.do'],
  ['P', 'pin.do'],
  ['U', 'unread.do'],
  ['L', 'message.link'],
  ['C', 'message.copy'],
  ['Del', 'message.delete'],
]
const GROUPS: [string, [string, string][]][] = [
  ['keys.everywhere', EVERYWHERE],
  ['keys.writing', WRITING],
  ['keys.message', MESSAGE],
]

export function Shortcuts({ onClose }: { onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('keys.title')} open onClose={onClose}>
      <Text tone="muted" size="small">{t('keys.about')}</Text>
      {GROUPS.map(([title, keys]) => (
        <Section key={title} title={t(title)}>
          <List label={t(title)}>
            {keys.map(([pressed, label]) => <ListItem key={pressed} title={t(label)} trailing={[{ kind: 'tag', label: pressed }]} />)}
          </List>
        </Section>
      ))}
    </Dialog>
  )
}
