import type { KeptStamp } from '../core/file.ts'
import type { Words } from '../core/words.ts'
import type { Host } from './host.ts'
import type { Bytes, Spot } from './model.ts'

export type OwnStamp = { name: string; bytes: Bytes; width: number; height: number }

const SHARP = 4
const LETTERS = 20
const HEIGHT = 36
const SIDE = 12
const LONGEST = 40
const LARGEST = 140
const MOST = 8
const MOST_BYTES = 85_000

export const STAMPS: readonly { name: string; words: Words; color: string }[] = [
  { name: 'Approved', words: ['Approved', 'Genehmigt'], color: '#1f9d55' },
  { name: 'NotApproved', words: ['Not approved', 'Nicht genehmigt'], color: '#d92d20' },
  { name: 'Draft', words: ['Draft', 'Entwurf'], color: '#1855ee' },
  { name: 'Final', words: ['Final', 'Endfassung'], color: '#1f9d55' },
  { name: 'Confidential', words: ['Confidential', 'Vertraulich'], color: '#d92d20' },
  { name: 'ForComment', words: ['For comment', 'Zur Stellungnahme'], color: '#1855ee' },
]

const bytesOf = async (canvas: HTMLCanvasElement, kind: string): Promise<Bytes | null> => {
  const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, kind, 0.85))
  return blob && new Uint8Array(await blob.arrayBuffer())
}
const pngOf = (canvas: HTMLCanvasElement) => bytesOf(canvas, 'image/png')

export async function drawnStamp(typed: string, color: string): Promise<OwnStamp | null> {
  const name = typed.trim().slice(0, LONGEST)
  const canvas = document.createElement('canvas')
  const pen = canvas.getContext('2d')
  if (!pen || !name) return null
  const font = `700 ${LETTERS}px Helvetica, Arial, sans-serif`
  const words = name.toLocaleUpperCase()
  pen.font = font
  const width = Math.ceil(pen.measureText(words).width) + 2 * SIDE
  canvas.width = width * SHARP
  canvas.height = HEIGHT * SHARP
  pen.scale(SHARP, SHARP)
  Object.assign(pen, { font, fillStyle: color, strokeStyle: color, lineWidth: 2.5, textBaseline: 'middle' })
  pen.beginPath()
  pen.roundRect(2, 2, width - 4, HEIGHT - 4, 5)
  pen.stroke()
  pen.fillText(words, SIDE, HEIGHT / 2 + 1)
  const bytes = await pngOf(canvas)
  return bytes && { name, bytes, width, height: HEIGHT }
}

export async function pictureStamp(file: { name: string; bytes: Bytes }): Promise<OwnStamp | null> {
  const picture = await createImageBitmap(new Blob([file.bytes])).catch(() => null)
  if (!picture) return null
  const by = Math.min(1, LARGEST / Math.max(picture.width, picture.height))
  const [width, height] = [picture.width * by, picture.height * by].map((side) => Math.max(1, Math.round(side))) as [number, number]
  const canvas = document.createElement('canvas')
  canvas.width = Math.min(picture.width, width * SHARP)
  canvas.height = Math.min(picture.height, height * SHARP)
  canvas.getContext('2d')?.drawImage(picture, 0, 0, canvas.width, canvas.height)
  picture.close()
  const small = await pngOf(canvas)
  const bytes = small && small.length > MOST_BYTES ? await bytesOf(canvas, 'image/jpeg') : small
  return bytes && { name: file.name.replace(/\.\w+$/, '').slice(0, LONGEST) || '1', bytes, width, height }
}

export const stampOf = ({ name, picture, width, height }: KeptStamp): OwnStamp => ({ name, width, height, bytes: Uint8Array.from(atob(picture), (letter) => letter.charCodeAt(0)) })

export const keptOf = ({ name, bytes, width, height }: OwnStamp): KeptStamp => ({ name, width, height, picture: btoa(Array.from(bytes, (byte) => String.fromCharCode(byte)).join('')) })

export function keepStamp({ frame, surface }: Host, own: OwnStamp): void {
  frame.set({ stamps: [own, ...frame.get().stamps.filter(({ name }) => name !== own.name)].slice(0, MOST) })
  if (own.bytes.length <= MOST_BYTES) surface.send('stamp', keptOf(own))
}

export function forgetStamp({ frame, surface }: Host, name: string): void {
  const { stamps, stamp } = frame.get()
  frame.set({ stamps: stamps.filter((own) => own.name !== name), ...(stamp.own?.name === name ? { tool: 'select' as const } : {}) })
  surface.send('stamp', { name, picture: null })
}

export async function stamped({ session, frame }: Host, { page, x, y }: Spot): Promise<void> {
  const { stamp } = frame.get()
  if (!stamp.own) return void (await session.act({ on: 'comment', do: 'stamp', page, area: [x - 60, y - 18, 120, 36], stamp: stamp.name, look: { color: stamp.color } }))
  const { name, bytes, width, height } = stamp.own
  await session.act({ on: 'comment', do: 'picture', page, area: [x - width / 2, y - height / 2, width, height], name }, bytes)
}
