import { FileBar, useFormat, useT, type useSurface } from '@a-cloud/ui'

export type Told = { undo: boolean; redo: boolean; writes: boolean; state: string; saved: string; losing: boolean }
type Look = { icon: 'accept' | 'refresh' | 'timer' | 'offline' | 'lock' | 'eye' | 'warning'; signal?: 'red' }

const STATES = {
  saved: { icon: 'accept' },
  waiting: { icon: 'refresh' },
  failed: { icon: 'warning', signal: 'red' },
  missing: { icon: 'warning', signal: 'red' },
  refused: { icon: 'lock', signal: 'red' },
  cut: { icon: 'offline', signal: 'red' },
  closed: { icon: 'lock', signal: 'red' },
  stopped: { icon: 'warning', signal: 'red' },
  looking: { icon: 'eye' },
  opening: { icon: 'timer' },
} satisfies Record<string, Look>

const MINUTES = [1, 3, 5, 10, 15, 30]

type State = keyof typeof STATES
const isState = (state: string): state is State => state in STATES

export function stateOf({ state, saved, writes }: Told): State {
  if (state !== 'open') return isState(state) ? state : 'opening'
  if (!writes) return 'looking'
  return isState(saved) ? saved : 'waiting'
}

type Props = { file: string; name: string; told: Told | null; surface: ReturnType<typeof useSurface>; talking: { count: number; isOpen: boolean; toggle: () => void }; onWork: (what: string) => void; onBack: () => void }

export function Bar({ file, name, told, surface, talking, onWork, onBack }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const state = told ? stateOf(told) : 'opening'
  const isStill = state === 'saved' || state === 'looking'
  const timers = MINUTES.map((minutes) => ({ id: `time ${minutes}`, label: fill('work.time', { n: minutes }), icon: 'timer' as const }))
  const work = [
    { id: 'search', label: t('work.search'), icon: 'search' as const, keys: 'mod+f' },
    { id: 'show', label: t('work.show'), icon: 'play' as const },
    ...(told?.writes ? [{ id: 'voting', label: t('work.voting'), icon: 'accept' as const, separator: true }, ...timers] : []),
  ]
  return (
    <FileBar
      title={name}
      icon={{ asset: 'icon.svg' }}
      node={file}
      back={{ label: t('all') }}
      status={{ text: t(`state.${state}`), ...STATES[state] }}
      start={[
        { id: 'undo', label: t('undo'), icon: 'undo', keys: 'mod+z', disabled: !told?.undo },
        { id: 'redo', label: t('redo'), icon: 'redo', keys: 'mod+shift+z', disabled: !told?.redo },
      ]}
      end={[
        { id: 'talk', label: t('talk'), icon: 'comment', count: talking.count, pressed: talking.isOpen },
        { id: 'work', label: t('work'), icon: 'timer', items: work },
        {
          id: 'more',
          label: t('more'),
          icon: 'more',
          items: [
            { id: 'rename', label: t('rename'), icon: 'edit', cloud: 'rename' },
            { id: 'versions', label: t('versions'), icon: 'clock', cloud: 'versions', disabled: !isStill },
            { id: 'out png', label: t('out.png'), icon: 'picture', separator: true },
            { id: 'out svg', label: t('out.svg'), icon: 'shapes' },
            { id: 'out pdf', label: t('out.pdf'), icon: 'file' },
            { id: 'out print', label: t('out.print'), icon: 'print', keys: 'mod+p' },
            { id: 'download', label: t('download'), icon: 'download', cloud: 'download', disabled: !isStill },
          ],
        },
        { id: 'share', label: t('share'), icon: 'share', cloud: 'share', main: true },
      ]}
      onAction={(action) => (action === 'talk' ? talking.toggle() : action === 'voting' || action.startsWith('time ') ? onWork(action) : surface.send('run', action))}
      onBack={onBack}
    />
  )
}
