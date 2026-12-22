import { existsSync, readFileSync } from 'node:fs'
import type { EngineSession } from '@/ui/editor/engine/session'
import { kindBuilt, openKind } from '../realKind'

export const pdfWasmBuilt = kindBuilt('pdf') && existsSync('tests/fixtures/pdf/form.pdf')

export const FORM_PDF = 'tests/fixtures/pdf/form.pdf'

export function openPdf(path = FORM_PDF): Promise<EngineSession> {
  return openKind('pdf', 'form.pdf', new Uint8Array(readFileSync(path)))
}
