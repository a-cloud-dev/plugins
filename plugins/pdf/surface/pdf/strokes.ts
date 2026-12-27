import { openRail, takeTool, type Host } from './host.ts'
import type { Box, FieldKind, Point, Spot, Tool } from './model.ts'
import { markChosen } from './layers/Marks.tsx'
import { stamped } from './stamps.ts'

export type Drawn = { from: Spot; last: Spot; tool: Tool; moved: boolean; strokes: readonly (readonly Point[])[]; box: Box }

const LEAST = 4
const SHORT_SIDE = 14

async function covered({ session }: Host, { from, box, moved }: Drawn): Promise<void> {
  const { chosen } = session.store.get()
  const parts = chosen?.parts ?? (moved && box[2] > LEAST && box[3] > LEAST ? [{ page: from.page, boxes: [box] }] : [])
  if (parts.length > 0) await session.act({ on: 'mark', do: 'cover', parts })
}

async function erased({ session }: Host, { from, strokes }: Drawn): Promise<void> {
  const path = strokes.flat()
  const near = ({ box }: { box: Box }) => path.some(([x, y]) => x > box[0] - 4 && y > box[1] - 4 && x < box[0] + box[2] + 4 && y < box[1] + box[3] + 4)
  const under = session.store.get().view.comments.filter((comment) => comment.page === from.page && comment.kind === 'Ink' && near(comment))
  for (const { index } of under.toReversed()) await session.act({ on: 'comment', do: 'erase', page: from.page, index, path, radius: 6 })
}

async function shaped({ session, frame }: Host, { tool, from, last, box }: Drawn): Promise<void> {
  const straight = tool === 'line' || tool === 'arrow'
  if (straight ? Math.hypot(box[2], box[3]) < LEAST : box[2] < LEAST || box[3] < LEAST) return
  const points = straight ? [[from.x, from.y], [last.x, last.y]] : [[box[0], box[1]], [box[0] + box[2], box[1] + box[3]]]
  await session.act({ on: 'comment', do: 'shape', page: from.page, figure: tool, points, look: frame.get().looks.shape })
}

const SIZES: Record<FieldKind, readonly [number, number]> = { text: [180, 22], date: [100, 22], check: [14, 14], radio: [14, 14], choice: [140, 22], list: [140, 60], signature: [180, 44] }

async function planted({ session, frame }: Host, { from, box }: Drawn): Promise<void> {
  const { kind } = frame.get()
  const [wide, high] = SIZES[kind]
  const area = box[2] < 8 || box[3] < 8 ? [from.x, from.y - high / 2, wide, high] : box
  const before = new Set(session.store.get().view.fields.map(({ name }) => name))
  const count = session.store.get().view.fields.filter((field) => field.kind === kind).length
  const more = kind === 'radio' ? { value: `Choice${count + 1}`, group: null } : kind === 'choice' || kind === 'list' ? { options: ['1', '2', '3'] } : {}
  const acted = await session.act({ on: 'form', do: 'add', page: from.page, area, kind: { as: kind, ...more }, name: null })
  const made = acted?.view.fields.find(({ name }) => !before.has(name))
  if (made) frame.set({ field: made.name, tool: 'select' })
}

async function cropped({ session, frame }: Host, { from, box }: Drawn): Promise<void> {
  if (box[2] < 20 || box[3] < 20) return
  const pages = session.store.get().view.pages.map((_, at) => at)
  await session.act({ on: 'sheet', do: 'crop', pages: frame.get().everywhere ? [from.page, ...pages.filter((page) => page !== from.page)] : [from.page], area: box })
  frame.set({ tool: 'content' })
}

export async function finish(host: Host, drawn: Drawn): Promise<void> {
  const { tool, from, strokes, box } = drawn
  const { session, frame } = host
  if (tool === 'highlight' || tool === 'underline' || tool === 'strike') return void (await markChosen(host, tool))
  if (tool === 'cover') return covered(host, drawn)
  if (tool === 'field') return planted(host, drawn)
  if (tool === 'crop') return cropped(host, drawn)
  if (tool === 'erase') return erased(host, drawn)
  if (tool === 'draw') return void (await session.act({ on: 'comment', do: 'draw', page: from.page, strokes, look: frame.get().looks.draw }))
  if (tool === 'rectangle' || tool === 'oval' || tool === 'line' || tool === 'arrow') return shaped(host, drawn)
  if (box[2] < LEAST || box[3] < LEAST) return
  frame.set({ writer: { tool, page: from.page, box } })
}

async function noted(host: Host, { page, x, y }: Spot): Promise<void> {
  const acted = await host.session.act({ on: 'comment', do: 'note', page, at: [x, y], look: { color: '#ffd84d' } })
  const made = acted?.changed ? host.session.newest('Text', page) : null
  takeTool(host, 'select')
  if (!made) return
  openRail(host, 'comments')
  host.frame.set({ comment: made, writing: 'text' })
}

async function signed({ session, frame }: Host, { page, x, y }: Spot): Promise<void> {
  const { signature, looks } = frame.get()
  if (!signature) return frame.set({ dialog: 'signature' })
  if ('text' in signature) return void (await session.act({ on: 'form', do: 'signTyped', page, at: [x, y], text: signature.text, height: 26, look: looks.sign }))
  const scale = Math.min(160 / signature.wide, 56 / signature.high)
  const strokes = signature.strokes.map((stroke) => stroke.map(([a, b]) => [x + a * scale, y - signature.high * scale + b * scale]))
  await session.act({ on: 'form', do: 'sign', page, strokes, look: looks.sign })
}

export async function place(host: Host, tool: Tool, spot: Spot): Promise<void> {
  const { session, frame } = host
  const { page, x, y } = spot
  const { looks } = frame.get()
  if (tool === 'note') return noted(host, spot)
  if (tool === 'text' || tool === 'type') return frame.set({ writer: { tool, page, box: [x, y - 9, 0, 0] } })
  if (tool === 'stamp') return stamped(host, spot)
  if (tool === 'sign') {
    await signed(host, spot)
    return takeTool(host, 'select')
  }
  const area = [x - SHORT_SIDE / 2, y - SHORT_SIDE / 2, SHORT_SIDE, SHORT_SIDE]
  await session.act({ on: 'form', do: 'stroke', page, area, sign: tool, look: looks.type })
}
