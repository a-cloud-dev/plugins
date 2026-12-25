import { Dialog, List, ListItem, Section, Text, useT } from '@a-cloud/ui'
import { pageKeys } from '../shared/keys.ts'

const EVERYWHERE: [string, string][] = [
  ['Ctrl/⌘ G', 'keys.jump'],
  ['Alt N', 'message.new'],
  ['Ctrl/⌘ K', 'nav.search'],
  ['Ctrl/⌘ F', 'keys.searchHere'],
  ['Ctrl/⌘ ⇧ 1 … 5', 'keys.areas'],
  ['Alt ↑ ↓', 'keys.next'],
  ['Alt ⇧ ↑ ↓', 'keys.nextUnread'],
  ['Ctrl/⌘ Alt U', 'keys.unreadOnly'],
  ['Ctrl/⌘ Alt Z', 'keys.clearFilter'],
  ['⇧ Esc', 'unreads.all'],
  ['Esc', 'keys.read'],
  ['Alt ⇧ L', 'keys.focusList'],
  ['Alt ⇧ M', 'keys.focusMessages'],
  ['Alt ⇧ R', 'keys.focusWriting'],
  ['Alt J', 'feed.newest'],
  ['Alt ⇧ A', 'keys.acceptVideo'],
  ['Alt ⇧ S', 'keys.acceptAudio'],
  ['Ctrl/⌘ ⇧ D', 'call.decline'],
  ['Ctrl/⌘ .', 'keys.title'],
]
const WRITING: [string, string][] = [
  ['Enter', 'keys.send'],
  ['⇧ Enter', 'keys.line'],
  ['Ctrl/⌘ ⇧ X', 'write.large'],
  ['Ctrl/⌘ Enter', 'keys.sendLarge'],
  ['↑', 'keys.editLast'],
  ['Alt R', 'keys.answerLast'],
  ['Ctrl/⌘ Alt R', 'keys.reactLast'],
  ['Alt ⇧ O', 'write.attach'],
  ['Ctrl/⌘ B', 'write.bold'],
  ['Ctrl/⌘ I', 'write.italic'],
  ['Ctrl/⌘ E', 'write.code'],
]
const MESSAGE: [string, string][] = [
  ['T', 'thread.answer'],
  ['Q', 'quote.answer'],
  ['R', 'react.more'],
  ['E', 'message.edit'],
  ['F', 'forward'],
  ['X', 'choose.do'],
  ['A', 'save.do'],
  ['M', 'remind.do'],
  ['P', 'pin.do'],
  ['U', 'unread.do'],
  ['L', 'message.link'],
  ['C', 'message.copy'],
  ['Del', 'message.delete'],
]
const lists = (calendar: boolean): [string, string][] => [['/', 'nav.search'], ...pageKeys(calendar).map(([keys, , label]) => [keys.toUpperCase(), label] as [string, string])]
const groups = (calendar: boolean): [string, [string, string][]][] => [
  ['keys.everywhere', EVERYWHERE],
  ['keys.writing', WRITING],
  ['keys.message', MESSAGE],
  ['keys.lists', lists(calendar)],
]

export function Shortcuts({ calendar, onClose }: { calendar: boolean; onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('keys.title')} open onClose={onClose}>
      <Text tone="muted" size="small">{t('keys.about')}</Text>
      {groups(calendar).map(([title, keys]) => (
        <Section key={title} title={t(title)}>
          <List label={t(title)}>
            {keys.map(([pressed, label]) => <ListItem key={pressed} title={t(label)} trailing={[{ kind: 'tag', label: pressed }]} />)}
          </List>
        </Section>
      ))}
    </Dialog>
  )
}
