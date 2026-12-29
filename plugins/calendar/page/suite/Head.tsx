import { AppHeader, Button, Hotkey, IconButton, Menu, Spacer, useT } from '@a-cloud/ui'
import { useEnv } from '@/state/env'
import { VIEWS } from '../shown.ts'
import { PHONE_CHOICES, type ShownView } from './views.ts'

type Commands = { today: () => void; previous: () => void; next: () => void; undo: () => void; redo: () => void; reload: () => void; edit: () => void; view: (view: string) => void }
type Sizes = { larger: (() => void) | null; smaller: (() => void) | null }
type Props = { title: string; view: ShownView; isNarrow: boolean; isTasksOpen: boolean; onTasks: () => void; canUndo: boolean; canRedo: boolean; commands: Omit<Commands, 'edit'>; sizes: Sizes | null }

export function Head({ title, view, isNarrow, isTasksOpen, onTasks, canUndo, canRedo, commands, sizes }: Props) {
  const t = useT()
  const env = useEnv()
  const views: readonly string[] = isNarrow ? PHONE_CHOICES : VIEWS
  const choose = (id: string) => (id === 'larger' ? sizes?.larger?.() : id === 'smaller' ? sizes?.smaller?.() : commands.view(id))
  const hours = sizes ? [{ id: 'larger', label: t('cal.hours.larger'), separator: true, disabled: sizes.larger === null }, { id: 'smaller', label: t('cal.hours.smaller'), disabled: sizes.smaller === null }] : []
  return (
    <AppHeader title={title}>
      <Button onPress={commands.today}>{t('cal.bar.today')}</Button>
      <IconButton icon="arrow-left" label={t('cal.previous')} onPress={commands.previous} />
      <IconButton icon="arrow-right" label={t('cal.next')} onPress={commands.next} />
      <Spacer />
      <IconButton icon="undo" label={t('cal.undo')} disabled={!canUndo} onPress={commands.undo} />
      <IconButton icon="redo" label={t('cal.redo')} disabled={!canRedo} onPress={commands.redo} />
      <IconButton icon="checklist" label={env.t('cal.tasks.beside')} pressed={isTasksOpen} onPress={onTasks} />
      <Menu label={t(`cal.view.${view}`)} items={[...views.map((id) => ({ id, label: t(`cal.view.${id}`), checked: id === view })), ...hours]} onChoose={choose} />
    </AppHeader>
  )
}

const VIEW_KEYS = { day: ['d', '1'], '4days': ['x', '4'], week: ['w', '2'], workweek: ['6'], month: ['m', '3'], year: ['y'], agenda: ['a', '5'] } as const

type KeysProps = { commands: Commands; onCreate: () => void; onDo: (command: string) => void }

export function Keys({ commands, onCreate, onDo }: KeysProps) {
  const t = useT()
  const keys = [
    ['t', 'cal.today', commands.today],
    ['j', 'cal.next', commands.next],
    ['n', 'cal.next', commands.next],
    ['k', 'cal.previous', commands.previous],
    ['p', 'cal.previous', commands.previous],
    ['z', 'cal.undo', commands.undo],
    ['mod+z', 'cal.undo', commands.undo],
    ['mod+shift+z', 'cal.redo', commands.redo],
    ['r', 'cal.reload', commands.reload],
    ['e', 'cal.edit', commands.edit],
    ['+', 'cal.calendar', () => onDo('calendar')],
    ['mod+p', 'cal.print', () => onDo('print')],
    ['c', 'cal.create', onCreate],
    ['s', 'cal.settings', () => onDo('settings')],
    ['q', 'cal.tasks', () => onDo('tasks')],
    ['g', 'cal.goto', () => onDo('goto')],
  ] as const
  return (
    <>
      {keys.map(([key, label, run]) => <Hotkey key={key} keys={key} label={t(label)} onPress={run} />)}
      {VIEWS.flatMap((view) => VIEW_KEYS[view].map((key) => <Hotkey key={key} keys={key} label={t(`cal.view.${view}`)} onPress={() => commands.view(view)} />))}
    </>
  )
}
