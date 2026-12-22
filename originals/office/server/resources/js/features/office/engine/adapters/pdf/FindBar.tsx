import { ChevronDownIcon, ChevronUpIcon, XIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { SearchField, ToolbarButton } from '@/ui/kit'
import type { EngineSession } from '@/ui/editor/engine/session'
import { runCommand } from '@/ui/editor/model/run'
import type { PdfView } from './types'

type Props = { session: EngineSession; view: PdfView; onClose: () => void }

export function FindBar({ session, view, onClose }: Props) {
  const t = useT()
  const close = () => {
    runCommand(session, 'find.clear', {})
    onClose()
  }
  return (
    <div role="search" data-testid="pdf-find" className="flex min-h-control flex-wrap items-center gap-2 border-b border-border bg-background px-3 py-1">
      <div className="w-72 max-w-full">
        <SearchField label={t('office.pdf.find')} placeholder={t('office.pdf.findPlaceholder')} inputProps={{ autoFocus: true }} onChange={(text) => runCommand(session, 'find.search', { query: text })} onSubmit={() => runCommand(session, 'find.next', {})} onClear={() => runCommand(session, 'find.clear', {})} />
      </div>
      <span data-testid="pdf-find-count" className="text-sm whitespace-nowrap text-muted-foreground">{view.matchCount > 0 ? t('office.pdf.matchOf', { n: view.matchIndex + 1, total: view.matchCount }) : t('office.pdf.noMatch')}</span>
      <ToolbarButton label={t('office.pdf.findPrevious')} icon={<ChevronUpIcon className="size-4" />} disabled={view.matchCount === 0} onClick={() => runCommand(session, 'find.previous', {})} />
      <ToolbarButton label={t('office.pdf.findNext')} icon={<ChevronDownIcon className="size-4" />} disabled={view.matchCount === 0} onClick={() => runCommand(session, 'find.next', {})} />
      <span className="flex-1" />
      <ToolbarButton label={t('office.pdf.findClose')} icon={<XIcon className="size-4" />} onClick={close} />
    </div>
  )
}
