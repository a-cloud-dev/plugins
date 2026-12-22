import { useReducer } from 'react'
import { ArrowDownIcon, ArrowUpIcon, XIcon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { Checkbox, TextField } from '@/ui/Fields'
import { ResizablePane } from '@/ui/ResizablePane'
import { useT } from '@/i18n'
import type { AdapterContext } from '@/ui/editor/adapter'
import { recordOf } from '@/ui/editor/model/formatState'
import { runCommand } from '@/ui/editor/model/run'

type Props = AdapterContext & { panel: string; onClose: () => void }

type Form = { text: string; replacement: string; matchCase: boolean; count: number | null }

function merge(state: Form, change: Partial<Form>): Form {
  return { ...state, ...change }
}

function countOf(session: AdapterContext['session']): number {
  const count = recordOf(session.outcome()?.result).count
  return typeof count === 'number' ? count : 0
}

export function FindReplacePanel({ session, readOnly, onClose, panel }: Props) {
  const t = useT()
  const [form, patch] = useReducer(merge, { text: '', replacement: '', matchCase: false, count: null })
  const { text, replacement, matchCase, count } = form
  const setReplacement = (value: string) => patch({ replacement: value })
  const options = { text, matchCase }
  const search = async (next: string, sensitive: boolean) => {
    patch({ text: next, matchCase: sensitive })
    if (next === '') return patch({ count: null })
    await runCommand(session, 'edit.find', { text: next, matchCase: sensitive })
    patch({ count: countOf(session) })
    await runCommand(session, 'edit.findNext', { text: next, matchCase: sensitive })
  }
  const step = (id: 'edit.findNext' | 'edit.findPrevious') => text !== '' && runCommand(session, id, options)
  const replace = async (id: 'edit.replace' | 'edit.replaceAll') => {
    if (text === '' || readOnly) return
    await runCommand(session, id, { ...options, with: replacement })
    await runCommand(session, 'edit.find', options)
    patch({ count: countOf(session) })
  }
  return (
    <ResizablePane storageKey="editor-find" side="right" defaultWidth={288} minWidth={240} maxWidth={440} data-testid="engine-find" aria-label={t('editor.find.aria')} className="gap-3 border-l border-border bg-background p-3" onKeyDown={(event) => event.key === 'Escape' && onClose()}>
      <div className="flex items-center justify-between">
        <h2 className="text-base font-semibold">{panel === 'replace' ? t('editor.find.replaceTitle') : t('editor.find.title')}</h2>
        <IconButton small icon={XIcon} label={t('editor.find.close')} onClick={onClose} />
      </div>
      <TextField label={t('editor.find.find')} value={text} autoFocus onChange={(event) => search(event.target.value, matchCase)} onKeyDown={(event) => event.key === 'Enter' && step(event.shiftKey ? 'edit.findPrevious' : 'edit.findNext')} />
      <TextField label={t('editor.find.replaceWith')} value={replacement} disabled={readOnly} onChange={(event) => setReplacement(event.target.value)} />
      <Checkbox label={t('editor.find.matchCase')} checked={matchCase} onChange={(event) => search(text, event.target.checked)} />
      <p role="status" data-testid="engine-find-count" className="text-sm text-muted-foreground">{count === null ? '' : t.plural('editor.find.matches', count)}</p>
      <div className="flex gap-2">
        <IconButton small icon={ArrowUpIcon} label={t('editor.find.previous')} onClick={() => step('edit.findPrevious')} />
        <IconButton small icon={ArrowDownIcon} label={t('editor.find.next')} onClick={() => step('edit.findNext')} />
        <span className="flex-1" />
        <Button variant="outlined" compact disabled={readOnly || count === 0} onClick={() => replace('edit.replace')}>{t('editor.find.replace')}</Button>
        <Button variant="outlined" compact disabled={readOnly || count === 0} onClick={() => replace('edit.replaceAll')}>{t('editor.find.replaceAll')}</Button>
      </div>
    </ResizablePane>
  )
}
