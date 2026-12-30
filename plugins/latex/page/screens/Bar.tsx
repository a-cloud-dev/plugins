import { FileBar, useNarrow, useT } from '@a-cloud/ui'

export type Told = { state: 'saved' | 'saving' | 'offline' | 'read' | 'long' | 'refused'; busy: boolean; undo: boolean; redo: boolean; auto: boolean; draft: boolean; halt: boolean; check: boolean; losing: boolean; suggesting: boolean; rich: boolean }

export const UNTOLD: Told = { state: 'saved', busy: false, undo: false, redo: false, auto: true, draft: false, halt: false, check: true, losing: false, suggesting: false, rich: false }

type Props = { title: string; told: Told; open: number; mayWrite: boolean; mayShare: boolean; onAction: (id: string) => void; onRename: (title: string) => void; onSearch: (words: string) => void; onBack: () => void; isPages: boolean }

const STATES = {
  saved: { icon: 'accept' },
  saving: { icon: 'refresh' },
  offline: { icon: 'offline', signal: 'red' },
  read: { icon: 'lock' },
  refused: { icon: 'offline', signal: 'red' },
  long: { icon: 'warning', signal: 'red' },
} as const

export function Bar({ title, told, open, mayWrite, mayShare, onAction, onRename, onSearch, onBack, isPages }: Props) {
  const t = useT()
  const isNarrow = useNarrow()
  const settings = mayWrite ? [{ id: 'settings', label: t('settings'), icon: 'settings' as const, separator: true }] : []
  const run = { id: told.busy ? 'stop' : 'typeset', label: t(told.busy ? 'bar.stop' : 'bar.typeset'), icon: told.busy ? ('close' as const) : ('play' as const), main: true }
  const link = told.state === 'offline' ? { text: t('apart.off'), icon: 'offline' as const, signal: 'red' as const } : { text: t('apart.on'), icon: 'accept' as const }
  if (isPages) return <FileBar title={title} icon={{ asset: 'logo.svg' }} back={{ label: t('all') }} status={link} start={[{ id: 'write', label: t('bar.write'), icon: 'edit' }]} end={[run]} onAction={onAction} onBack={onBack} />
  return (
    <FileBar
      title={title}
      icon={{ asset: 'logo.svg' }}
      back={{ label: t('all') }}
      status={{ text: t(`state.${told.state}`), ...STATES[told.state] }}
      start={[
        ...(isNarrow ? [] : [{ id: 'files', label: t('bar.files'), icon: 'folder' as const }]),
        { id: 'rich', label: t('bar.rich'), icon: 'read', pressed: told.rich },
        { id: 'undo', label: t('bar.undo'), icon: 'undo', keys: 'mod+z', disabled: !told.undo },
        { id: 'redo', label: t('bar.redo'), icon: 'redo', keys: 'mod+shift+z', disabled: !told.redo },
      ]}
      end={[
        { id: told.busy ? 'stop' : 'typeset', label: t(told.busy ? 'bar.stop' : 'bar.typeset'), icon: told.busy ? 'close' : 'play', keys: 'mod+enter', main: true },
        ...(isNarrow ? [] : [{ id: 'remarks', label: open > 0 ? `${t('bar.remarks')} (${open})` : t('bar.remarks'), icon: 'comment' as const }]),
        ...(mayShare ? [{ id: 'share', label: t('bar.share'), icon: 'share' as const }] : []),
        {
          id: 'more',
          label: t('bar.more'),
          icon: 'more',
          items: [
            { id: 'auto', label: t('bar.auto'), checked: told.auto },
            { id: 'draft', label: t('bar.draft'), checked: told.draft },
            { id: 'halt', label: t('bar.halt'), checked: told.halt },
            { id: 'check', label: t('bar.check'), checked: told.check },
            ...(mayWrite ? [{ id: 'suggest', label: t('bar.suggest'), checked: told.suggesting }] : []),
            { id: 'fresh', label: t('bar.fresh'), icon: 'refresh' },
            { id: 'count', label: t('bar.count'), icon: 'sum' },
            { id: 'keep', label: t('bar.keep'), icon: 'upload' },
            { id: 'pages', label: t('bar.pages'), icon: 'open' },
            { id: 'log', label: t('bar.log'), icon: 'text-box' },
            { id: 'past', label: t('bar.past'), icon: 'clock' },
            { id: 'symbols', label: t('bar.symbols'), icon: 'function' },
            { id: 'larger', label: t('bar.larger'), icon: 'zoom-in', separator: true },
            { id: 'smaller', label: t('bar.smaller'), icon: 'zoom-out' },
            { id: 'find', label: t('bar.find'), icon: 'search', keys: 'mod+shift+f', separator: true },
            ...settings,
          ],
        },
      ]}
      search={{ placeholder: t('bar.search') }}
      onAction={onAction}
      onSearch={onSearch}
      onBack={onBack}
      {...(mayWrite ? { onRename } : {})}
    />
  )
}
