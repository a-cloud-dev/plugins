import { FileBar, useT, useVisit, type useSurface } from '@a-cloud/ui'
import { get } from '../generated.ts'

export type BarState = {
  state: 'saved' | 'changed' | 'saving' | 'conflict' | 'refused' | 'failed' | 'locked' | 'open' | 'loading'
  undo: boolean
  redo: boolean
  print: boolean
  panel: string | null
  losing: boolean
}

type Props = { file: string; name: string; told: BarState | null; surface: ReturnType<typeof useSurface> }

const STATES = {
  saved: { icon: 'accept' },
  changed: { icon: 'refresh' },
  saving: { icon: 'refresh' },
  open: { icon: 'refresh' },
  loading: { icon: 'timer' },
  conflict: { icon: 'warning', signal: 'red' },
  refused: { icon: 'lock', signal: 'red' },
  failed: { icon: 'offline', signal: 'red' },
  locked: { icon: 'lock' },
} as const

const TOOLS = [
  { id: 'edit', icon: 'edit' },
  { id: 'comment', icon: 'comment' },
  { id: 'pages', icon: 'page' },
  { id: 'sign', icon: 'note' },
  { id: 'form', icon: 'text-box' },
  { id: 'combine', icon: 'copy' },
  { id: 'export', icon: 'forward' },
  { id: 'scan', icon: 'search' },
  { id: 'measure', icon: 'chart' },
  { id: 'compress', icon: 'archive' },
  { id: 'protect', icon: 'protect' },
  { id: 'redact', icon: 'eye' },
  { id: 'compare', icon: 'compare' },
  { id: 'press', icon: 'print' },
  { id: 'access', icon: 'accessibility' },
] as const

const FIRST = ['edit', 'export']

export function Bar({ file, name, told, surface }: Props) {
  const t = useT()
  const visit = useVisit()
  const off = told === null
  const still = told?.state === 'saved' || told?.state === 'locked'
  const tool = ({ id, icon }: (typeof TOOLS)[number]) => ({ id, icon, label: t(`tool.${id}`) })
  return (
    <FileBar
      title={name}
      icon={{ asset: 'logo.svg' }}
      node={file}
      back={{ label: t('all') }}
      {...(told ? { status: { text: t(`state.${told.state}`), ...STATES[told.state] } } : {})}
      start={[
        { id: 'undo', label: t('undo'), icon: 'undo', keys: 'mod+z', disabled: !told?.undo },
        { id: 'redo', label: t('redo'), icon: 'redo', keys: 'mod+shift+z', disabled: !told?.redo },
        { id: 'all', label: t('tool.all'), icon: 'app', disabled: off, pressed: told?.panel === 'all' },
        ...TOOLS.filter(({ id }) => FIRST.includes(id)).map((one) => ({ ...tool(one), disabled: off, pressed: told?.panel === one.id })),
      ]}
      end={[
        { id: 'print', label: t('print'), icon: 'print', keys: 'mod+p', disabled: !told?.print },
        { id: 'download', label: t('download'), icon: 'download', cloud: 'download', disabled: !off && !still },
        {
          id: 'more',
          label: t('more'),
          icon: 'more',
          items: [
            { id: 'about', label: t('about'), icon: 'file', keys: 'mod+d', disabled: off },
            { id: 'rename', label: t('rename'), icon: 'edit', cloud: 'rename' },
            { id: 'versions', label: t('versions'), icon: 'clock', cloud: 'versions', disabled: !off && !still },
          ],
        },
        { id: 'share', label: t('share'), icon: 'share', cloud: 'share', main: true },
      ]}
      search={{ placeholder: t('find'), commands: TOOLS.filter(({ id }) => !FIRST.includes(id)).map((one) => ({ ...tool(one), disabled: off })) }}
      onAction={(action) => surface.send('run', action)}
      onTitle={() => surface.send('run', 'about')}
      onSearch={(words) => surface.send('find', words)}
      onBack={() => (off ? void visit('get', get('/')) : surface.send('run', 'home'))}
    />
  )
}
