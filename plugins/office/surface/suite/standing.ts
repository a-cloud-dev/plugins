import type { Session } from '../core/session.ts'

type Pos = readonly [story: unknown, path: unknown, off: number]
type Corners = readonly [top: number, left: number, bottom: number, right: number]

const letters = (column: number): string => (column < 0 ? '' : letters(Math.floor(column / 26) - 1) + String.fromCharCode(65 + (column % 26)))

export function areaOf([sheet, [row, column], ranges]: readonly [string, readonly [number, number], readonly Corners[]]): string {
  const [top, left, bottom, right] = ranges.at(-1) ?? [row, column, row, column]
  const from = `${letters(left)}${top + 1}`
  const to = `${letters(right)}${bottom + 1}`
  return `'${sheet.replaceAll("'", "''")}'!${from === to ? from : `${from}:${to}`}`
}

export async function inText(session: Session, own: unknown): Promise<void> {
  const [anchor, focus] = own as readonly [Pos, Pos]
  const placed = ([story, path, off]: Pos) => ({ pos: { story, path, off } })
  await session.attempt('caret.set', placed(anchor))
  if (JSON.stringify(anchor) !== JSON.stringify(focus)) await session.attempt('caret.set', { ...placed(focus), extend: true })
}

export const placeOf = async (session: Session): Promise<string> => JSON.stringify((await session.ask<{ own: unknown }>('surface.places'))?.own ?? null)

export const inSheet = (session: Session, own: unknown): Promise<unknown> => session.attempt('edit.goTo', { reference: areaOf(own as Parameters<typeof areaOf>[0]) })

type Written = { shape: number; anchor: readonly number[]; caret: readonly number[]; cell?: readonly number[]; notes?: boolean }

export async function inSlides(session: Session, own: unknown): Promise<void> {
  const [index, shapes, text] = own as readonly [number, readonly number[], Written | null]
  await session.attempt('slide.go', { index })
  if (shapes?.length) await session.attempt('edit.select', { ids: shapes })
  if (!text || text.notes) return
  await session.attempt('text.edit', { id: text.shape, cell: text.cell })
  await session.attempt('text.select', { anchor: text.anchor, caret: text.caret })
}

export async function stood<S extends Session>(session: S, at: string, stand: (session: S, own: unknown) => Promise<unknown>): Promise<void> {
  try {
    const own: unknown = JSON.parse(at)
    if (Array.isArray(own)) await stand(session, own)
  } catch {
    return
  }
}
