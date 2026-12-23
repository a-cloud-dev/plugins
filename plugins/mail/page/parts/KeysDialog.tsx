import { Dialog, Properties, Property, Stack, Text, useT } from '@a-cloud/ui'

const GROUPS: [string, [string, string][]][] = [
  ['keys.go', [['g i', 'place.inbox'], ['g s', 'place.starred'], ['g b', 'place.snoozed'], ['g t', 'place.sent'], ['g d', 'place.drafts'], ['g a', 'place.all'], ['/', 'search']]],
  ['keys.list', [['j · k', 'keys.move'], ['Enter · o', 'keys.open'], ['u', 'back'], ['x', 'choose'], ['* a · * n', 'keys.all'], ['* u · * s', 'keys.some']]],
  ['keys.act', [['c', 'compose'], ['r · a · f', 'keys.answer'], ['e', 'act.archive'], ['#', 'act.trash'], ['!', 'act.spam'], ['s', 'act.star'], ['b', 'act.snooze'], ['l', 'act.label'], ['v', 'act.move'], ['m', 'act.mute'], ['Shift+I · Shift+U', 'keys.read'], ['z', 'undo'], ['Ctrl+Enter', 'send']]],
]

export function KeysDialog({ onClose }: { onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('keys')} open onClose={onClose}>
      <Stack gap={3}>
        {GROUPS.map(([title, keys]) => (
          <Stack key={title} gap={1}>
            <Text>{t(title)}</Text>
            <Properties label={t(title)}>
              {keys.map(([key, name]) => (
                <Property key={key} label={key}>
                  <Text>{t(name)}</Text>
                </Property>
              ))}
            </Properties>
          </Stack>
        ))}
        <Text tone="muted" size="small">{t('keys.note')}</Text>
      </Stack>
    </Dialog>
  )
}
