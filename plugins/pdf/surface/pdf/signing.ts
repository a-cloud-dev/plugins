import type { Host, Signature } from './host.ts'
import type { Box, Comment, Look, Order } from './model.ts'

export type SignPlace = { page: number; box: Box }

const FILLS = 0.88
const LARGEST = 26
const LETTER = 0.5
const DRAWN = new Set(['Ink', 'Stamp'])

export function signatureIn(signature: Exclude<Signature, null>, page: number, [x, y, wide, high]: Box, look: Look): Order {
  if ('text' in signature) {
    const height = Math.min(LARGEST, high * FILLS, (wide * FILLS) / (Math.max(1, signature.text.length) * LETTER))
    return { on: 'form', do: 'signTyped', page, at: [x + (wide * (1 - FILLS)) / 2, y + high / 2], text: signature.text, height, look }
  }
  const scale = Math.min((wide * FILLS) / signature.wide, (high * FILLS) / signature.high)
  const [left, top] = [x + (wide - signature.wide * scale) / 2, y + (high - signature.high * scale) / 2]
  return { on: 'form', do: 'sign', page, strokes: signature.strokes.map((stroke) => stroke.map(([a, b]) => [left + a * scale, top + b * scale])), look }
}

export async function signIn({ session, frame }: Host, place: SignPlace): Promise<void> {
  const { signature, looks } = frame.get()
  if (!signature) return frame.set({ signing: place, dialog: 'signature' })
  frame.set({ signing: null })
  await session.act(signatureIn(signature, place.page, place.box, looks.sign))
}

export function isSignedOver(comments: readonly Pick<Comment, 'page' | 'kind' | 'box' | 'filled'>[], page: number, [x, y, wide, high]: Box): boolean {
  return comments.some(({ page: on, kind, box, filled }) => {
    const [across, down] = [box[0] + box[2] / 2, box[1] + box[3] / 2]
    return on === page && filled && DRAWN.has(kind) && across > x && across < x + wide && down > y && down < y + high
  })
}
