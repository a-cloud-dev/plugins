import type { EngineSession } from '@/ui/editor/engine/session'
import { recordOf } from '@/ui/editor/model/formatState'
import { downloadBase64 } from './files'
import { EMPTY_PDF } from './types'
import { isPdfView } from './usePdfView'

const EDITING = /^(annot|form|page|redact)\./
const CREATES = /^(annot\.(highlight|underline|strikeout|note|freetext|ink|rectangle|oval|line)|redact\.mark)$/
const ON_SELECTED_PAGES = new Set(['page.rotate', 'page.delete', 'page.extract'])
const AFTER_SELECTED_PAGE = new Set(['page.insertBlank', 'page.insertFrom'])

function selectedOf(session: EngineSession): number[] {
  const found = session.lastWindow({})
  return isPdfView(found) ? found.selectedPages : EMPTY_PDF.selectedPages
}

function download(session: EngineSession, params: unknown): unknown {
  const selected = selectedOf(session)
  const next = { pages: selected, ...recordOf(params) }
  void session.query('page.extract', next).then((done) => {
    const bytes = recordOf(done).bytes
    if (typeof bytes === 'string') downloadBase64(bytes, 'extract.pdf')
  })
  return next
}

export function prepareFor(session: EngineSession, now: () => number = () => Date.now(), makeId: () => string = () => crypto.randomUUID()) {
  return (command: string, params: unknown): unknown => {
    if (command === 'page.extract') return download(session, params)
    if (!EDITING.test(command)) return params
    const next: Record<string, unknown> = { time: Math.floor(now() / 1000), ...recordOf(params) }
    if (CREATES.test(command) && next['@id'] === undefined) next['@id'] = makeId()
    const selected = selectedOf(session)
    if (ON_SELECTED_PAGES.has(command) && next.pages === undefined) next.pages = selected
    if (AFTER_SELECTED_PAGE.has(command) && next.at === undefined) next.at = Math.max(-1, ...selected) + 1
    return next
  }
}
