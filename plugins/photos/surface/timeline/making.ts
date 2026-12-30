import { nameOf } from './whole.ts'
import { isVideo, keyOf, type Area, type Cell } from './types.ts'

const SIDE = 1600
const MOST_BYTES = 1024 * 1024
const DARK = 16
const BY_THE_CLOUD = ['image/jpeg', 'image/png', 'image/webp', 'image/gif']

export type Size = { width: number; height: number }

export function fitted({ width, height }: Size): Size {
  const scale = Math.min(1, SIDE / Math.max(width, height))
  return { width: Math.max(1, Math.round(width * scale)), height: Math.max(1, Math.round(height * scale)) }
}

export function isDark(colours: Uint8ClampedArray): boolean {
  let brightest = 0
  for (let at = 0; at < colours.length; at += 4) brightest = Math.max(brightest, colours[at] ?? 0, colours[at + 1] ?? 0, colours[at + 2] ?? 0)
  return brightest < DARK
}

export const isMissing = (cell: Cell): boolean => !BY_THE_CLOUD.includes(cell.media)

const encoded = (canvas: HTMLCanvasElement, quality: number) => new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/jpeg', quality))

async function jpegOf(source: CanvasImageSource, size: Size): Promise<Blob | undefined> {
  const canvas = document.createElement('canvas')
  Object.assign(canvas, fitted(size))
  const brush = canvas.getContext('2d', { willReadFrequently: true })
  brush?.drawImage(source, 0, 0, canvas.width, canvas.height)
  const colours = brush?.getImageData(0, 0, canvas.width, canvas.height).data
  if (!colours || isDark(colours)) return undefined
  for (const quality of [0.85, 0.7, 0.5]) {
    const blob = await encoded(canvas, quality)
    if (blob && blob.size <= MOST_BYTES) return blob
  }
  return undefined
}

export type Making = {
  need: (cell: Cell) => void
  wanted: () => number[]
  arrived: () => void
  film: (cell: Cell, video: HTMLVideoElement) => void
}

export function makingOf(surface: Area, onMade: (cell: Cell, picture: Blob) => void, onWant: () => void): Making {
  const waiting = new Map<string, Cell>()
  const done = new Set<string>()
  const unknown = new Set<string>()
  let isBusy = false

  const give = async (cell: Cell, picture: Blob | undefined) => {
    if (!picture) return false
    onMade(cell, picture)
    surface.send('preview', { id: cell.id, file: await surface.upload('preview.jpg', picture) })
    return true
  }
  const make = async (cell: Cell) => {
    const address = URL.createObjectURL(new Blob([await surface.read(nameOf(cell))], { type: cell.media }))
    const picture = new Image()
    try {
      picture.src = address
      await picture.decode()
    } catch {
      unknown.add(cell.media)
      return
    } finally {
      URL.revokeObjectURL(address)
    }
    await give(cell, await jpegOf(picture, { width: picture.naturalWidth, height: picture.naturalHeight }))
  }
  const next = () => [...waiting].find(([, { media }]) => !unknown.has(media))
  const arrived = async () => {
    const found = next()
    if (!found || isBusy || !surface.files.includes(nameOf(found[1]))) return
    isBusy = true
    waiting.delete(found[0])
    await make(found[1]).catch(() => undefined)
    isBusy = false
    if (next()) onWant()
  }

  return {
    need: (cell) => {
      const key = keyOf(cell)
      if (isVideo(cell) || !isMissing(cell) || unknown.has(cell.media) || done.has(key)) return
      done.add(key)
      waiting.set(key, cell)
      onWant()
    },
    wanted: () => {
      const found = next()
      return found ? [found[1].id] : []
    },
    arrived: () => void arrived(),
    film: (cell, video) => {
      let isGiven = false
      const look = async () => {
        if (isGiven || video.videoWidth === 0) return
        isGiven = true
        const picture = await jpegOf(video, { width: video.videoWidth, height: video.videoHeight }).catch(() => undefined)
        isGiven = await give(cell, picture).catch(() => true)
      }
      video.requestVideoFrameCallback(() => void look())
      video.addEventListener('timeupdate', () => void look())
    },
  }
}
