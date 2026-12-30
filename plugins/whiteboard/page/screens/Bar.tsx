import { FileBar, useT, type useSurface } from '@a-cloud/ui'

export type Told = { undo: boolean; redo: boolean; writes: boolean; state: string; saved: string; losing: boolean }
type Look = { icon: 'accept' | 'refresh' | 'timer' | 'offline' | 'lock' | 'eye' | 'warning'; signal?: 'red' }

const STATES = {
  saved: { icon: 'accept' },
  waiting: { icon: 'refresh' },
  failed: { icon: 'warning', signal: 'red' },
  refused: { icon: 'lock', signal: 'red' },
  cut: { icon: 'offline', signal: 'red' },
  closed: { icon: 'lock', signal: 'red' },
  looking: { icon: 'eye' },
  opening: { icon: 'timer' },
} satisfies Record<string, Look>

type State = keyof typeof STATES
const isState = (state: string): state is State => state in STATES

export function stateOf({ state, saved, writes }: Told): State {
  if (state !== 'open') return isState(state) ? state : 'opening'
  if (!writes) return 'looking'
  return isState(saved) ? saved : 'waiting'
}

type Props = { file: string; name: string; told: Told | null; surface: ReturnType<typeof useSurface>; talking: { count: number; isOpen: boolean; toggle: () => void }; onBack: () => void }

export function Bar({ file, name, told, surface, talking, onBack }: Props) {
  const t = useT()
  const state = told ? stateOf(told) : 'opening'
  const isStill = state === 'saved' || state === 'looking'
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
        {
          id: 'more',
          label: t('more'),
          icon: 'more',
          items: [
            { id: 'rename', label: t('rename'), icon: 'edit', cloud: 'rename' },
            { id: 'versions', label: t('versions'), icon: 'clock', cloud: 'versions', disabled: !isStill },
            { id: 'download', label: t('download'), icon: 'download', cloud: 'download', disabled: !isStill },
          ],
        },
        { id: 'share', label: t('share'), icon: 'share', cloud: 'share', main: true },
      ]}
      onAction={(action) => (action === 'talk' ? talking.toggle() : surface.send('run', action))}
      onBack={onBack}
    />
  )
}
