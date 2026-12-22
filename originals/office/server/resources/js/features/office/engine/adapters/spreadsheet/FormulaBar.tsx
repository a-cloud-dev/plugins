import { useState, useSyncExternalStore } from 'react'
import { CheckIcon, ChevronDownIcon, ChevronUpIcon, XIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { useGridView } from './useGridView'
import { PlainInput, PlainTextarea } from '@/ui/Fields'
import { ToolbarDivider } from '@/ui/ToolbarDivider'
import { ToolbarButton } from '@/ui/kit'
import { cn } from '@/ui/cn'
import type { AdapterContext } from '@/ui/editor/adapter'
import { EMPTY_GRID } from './empty'
import { accept, editOf, withFunction } from './edit'
import { FunctionPicker } from './FunctionPicker'
import { NameBox } from './NameBox'

export function FormulaBar({ session, readOnly }: AdapterContext) {
  const t = useT()
  const view = useGridView(session, { rows: 1, cols: 1 }, EMPTY_GRID)
  const store = editOf(session)
  const edit = useSyncExternalStore(store.subscribe, store.get, store.get)
  const [expanded, setExpanded] = useState(false)
  const shown = edit.active ? edit.text : view.formula
  const formula = shown.startsWith('=')
  const field = { 'aria-label': t('office.grid.formula'), 'data-testid': 'formula-input', readOnly, value: shown, className: cn('text-sm', formula && 'font-mono') }
  const keys = (event: React.KeyboardEvent) => {
    if (event.key === 'Enter' && !(expanded && event.shiftKey)) {
      event.preventDefault()
      accept(session, { dr: 1, dc: 0 })
    } else if (event.key === 'Escape') store.cancel()
  }
  return (
    <div data-testid="formula-bar" className="relative flex h-10 shrink-0 items-center gap-1.5 border-b border-border bg-background px-2">
      <NameBox session={session} view={view} />
      <ToolbarDivider className="mx-0.5" />
      <ToolbarButton label={t('office.grid.cancel')} icon={<XIcon className="size-4" />} disabled={!edit.active} onClick={() => store.cancel()} data-testid="formula-cancel" />
      <ToolbarButton label={t('office.grid.accept')} icon={<CheckIcon className="size-4" />} disabled={!edit.active} onClick={() => accept(session, null)} data-testid="formula-accept" />
      <FunctionPicker disabled={readOnly} onPick={(name) => store.type(withFunction(edit, name))} />
      <PlainInput {...field} onChange={(event) => store.type(event.target.value)} onKeyDown={keys} className={cn(field.className, 'min-w-0 flex-1')} />
      <ToolbarButton label={expanded ? t('office.grid.collapse') : t('office.grid.expand')} icon={expanded ? <ChevronUpIcon className="size-4" /> : <ChevronDownIcon className="size-4" />} onClick={() => setExpanded(!expanded)} data-testid="formula-expand" />
      {expanded ? (
        <PlainTextarea {...field} data-testid="formula-area" rows={3} className={cn(field.className, 'absolute top-full right-2 left-2 z-20 mt-1 resize-none shadow-md')} onChange={(event) => store.type(event.target.value)} onKeyDown={keys} />
      ) : null}
    </div>
  )
}
