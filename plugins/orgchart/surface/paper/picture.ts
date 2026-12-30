import { drawBlocks, type Print } from './draw.ts'
import { canvasPen } from './pen.ts'
import type { Sheet } from './sheets.ts'

const EDGE = 24
const MOST_SIDE = 16_000
const MOST_POINTS = 120_000_000
const SHARP = 2
const LEAST = 0.6

export async function pictureOf(sheet: Sheet, print: Print): Promise<Blob | null> {
  const [width, height] = [sheet.width + 2 * EDGE, sheet.height + 2 * EDGE]
  const scale = Math.min(SHARP, MOST_SIDE / width, MOST_SIDE / height, Math.sqrt(MOST_POINTS / (width * height)))
  if (scale < LEAST) return null
  const canvas = document.createElement('canvas')
  Object.assign(canvas, { width: Math.ceil(width * scale), height: Math.ceil(height * scale) })
  const context = canvas.getContext('2d')
  if (!context) return null
  context.fillStyle = '#ffffff'
  context.fillRect(0, 0, canvas.width, canvas.height)
  context.scale(scale, scale)
  drawBlocks(canvasPen(context), sheet, { x: EDGE, y: EDGE, scale: 1 }, print)
  return new Promise((resolve) => canvas.toBlob(resolve, 'image/png'))
}
