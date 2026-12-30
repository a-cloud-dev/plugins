import { FileBar, useNarrow, useT } from '@a-cloud/ui'

export type Told = { state: 'saved' | 'saving' | 'offline' | 'read' | 'long' | 'refused'; busy: boolean; undo: boolean; redo: boolean; auto: boolean; draft: boolean; halt: boolean; check: boolean; spelling: boolean; vim: boolean; losing: boolean; suggesting: boolean; rich: boolean; letters: number }

export const UNTOLD: Told = { state: 'saved', busy: false, undo: false, redo: false, auto: true, draft: false, halt: false, check: true, spelling: true, vim: false, losing: false, suggesting: false, rich: false, letters: 2 }

type Props = { title: string; told: Told; open: number; mayWrite: boolean; mayShare: boolean; onAction: (id: string) => void; onRename: (title: string) => void; onSearch: (words: string) => void; onBack: () => void; isPages: boolean; hasCode?: boolean; hasZotero?: boolean }

const STATES = {
  saved: { icon: 'accept' },
  saving: { icon: 'refresh' },
  offline: { icon: 'offline', signal: 'red' },
  read: { icon: 'lock' },
  refused: { icon: 'offline', signal: 'red' },
  long: { icon: 'warning', signal: 'red' },
} as const

export function Bar({ title, told, open, mayWrite, mayShare, onAction, onRename, onSearch, onBack, isPages, hasCode = false, hasZotero = false }: Props) {
  const t = useT()
  const isNarrow = useNarrow()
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
            ...(mayWrite ? [{ id: 'suggest', label: t('bar.suggest'), checked: told.suggesting }] : []),
            ...(mayWrite || mayShare ? [] : [{ id: 'wish', label: t('bar.wish'), icon: 'edit' as const }]),
            { id: 'past', label: t('bar.past'), icon: 'clock' },
            { id: 'symbols', label: t('bar.symbols'), icon: 'function' },
            ...(isNarrow ? [] : [{ id: 'find', label: t('bar.find'), icon: 'search' as const, keys: 'mod+shift+f' }, { id: 'count', label: t('bar.count'), icon: 'sum' as const }]),
            ...(hasCode ? [{ id: 'code', label: t('code'), icon: 'refresh' as const }] : []),
            ...(hasZotero ? [{ id: 'zotero', label: t('zotero'), icon: 'download' as const }] : []),
            { id: 'settings', label: t('settings'), icon: 'settings', separator: true },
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
