import { EngineSession } from '@/ui/editor/engine/session'
import { kindBuilt, openKind } from '../realKind'

export const sheetWasmBuilt = kindBuilt('spreadsheet')

export const CSV = 'Item,Qty,Price,Total\nPen,4,1.5,\nInk,2,7.25,\n,,,\n'

const FORMULAS: readonly (readonly [string, string])[] = [['D2', '=B2*C2'], ['D3', '=B3*C3'], ['D4', '=SUM(D2:D3)']]

export async function openSheet(name = 'book.csv', text: string | Uint8Array = CSV): Promise<EngineSession> {
  const session = await openKind('spreadsheet', name, typeof text === 'string' ? new TextEncoder().encode(text) : text)
  if (text === CSV) for (const [cell, input] of FORMULAS) await session.run('cell.set', { cell, input })
  return session
}
