import { useT } from '@/i18n'
import type { AdapterContext } from '@/ui/editor/adapter'
import { useCurrentPage, usePdfView } from './usePdfView'

export function Status({ session }: AdapterContext) {
  const t = useT()
  const view = usePdfView(session)
  const page = useCurrentPage(session)
  return (
    <>
      <span data-testid="engine-status-page">{t('editor.status.page', { page: Math.min(page, Math.max(1, view.pages.length)), total: view.pages.length })}</span>
      {view.matchCount > 0 ? <span data-testid="engine-status-matches">{t('office.pdf.matchOf', { n: view.matchIndex + 1, total: view.matchCount })}</span> : null}
      {view.selectedText ? <span data-testid="engine-status-selection">{t('office.pdf.selectedChars', { n: view.selectedText.length })}</span> : null}
    </>
  )
}
