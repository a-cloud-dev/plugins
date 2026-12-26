import { Hotkey, useT } from '@a-cloud/ui'
import { VIEWS } from './shown.ts'

const VIEW_KEYS = { day: 'd', '4days': 'x', week: 'w', workweek: '6', month: 'm', year: 'y', agenda: 'a' } as const

const KEYS = [
  { keys: 't', id: 'today', label: 'cal.today' },
  { keys: 'j', id: 'next', label: 'cal.next' },
  { keys: 'n', id: 'next', label: 'cal.next' },
  { keys: 'k', id: 'previous', label: 'cal.previous' },
  { keys: 'p', id: 'previous', label: 'cal.previous' },
  { keys: 'z', id: 'undo', label: 'cal.undo' },
] as const

const OPENING = [
  { keys: 'c', id: 'create', label: 'cal.create' },
  { keys: 's', id: 'settings', label: 'cal.settings' },
  { keys: 'q', id: 'tasks', label: 'cal.tasks' },
] as const

type Props = { onPress: (id: string) => void; onOpen: (id: string) => void }

export function Keys({ onPress, onOpen }: Props) {
  const t = useT()
  return (
    <>
      {KEYS.map(({ keys, id, label }) => <Hotkey key={keys} keys={keys} label={t(label)} onPress={() => onPress(id)} />)}
      {OPENING.map(({ keys, id, label }) => <Hotkey key={keys} keys={keys} label={t(label)} onPress={() => onOpen(id)} />)}
      {VIEWS.map((view) => <Hotkey key={view} keys={VIEW_KEYS[view]} label={t(`cal.view.${view}`)} onPress={() => onPress(`view:${view}`)} />)}
    </>
  )
}
