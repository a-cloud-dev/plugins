import { describedLike, turnedFile, turnedOn, turnIn } from './described.ts'
import { cutOf, isAll, type Cut, type Frame } from './frame.ts'
import { isPlain, lightAll, type Light } from './light.ts'

const QUALITY = 0.92
const MOVING = { 'image/png': 'acTL', 'image/webp': 'ANIM' }
const HEAD = 4096

export type Change = { quarters: number; frame: Frame; light: Light }

const sizeOf = ({ width, height }: ImageBitmap, quarters: number) => (quarters % 2 === 0 ? { width, height } : { width: height, height: width })

export function drawn(picture: ImageBitmap, quarters: number, cut: Cut, scale = 1): HTMLCanvasElement {
  const canvas = document.createElement('canvas')
  canvas.width = Math.max(1, Math.round(cut.width * scale))
  canvas.height = Math.max(1, Math.round(cut.height * scale))
  const brush = canvas.getContext('2d')
  if (!brush) throw new Error('no canvas')
  const { width, height } = sizeOf(picture, quarters)
  brush.imageSmoothingQuality = 'high'
  brush.scale(scale, scale)
  brush.translate(width / 2 - cut.x, height / 2 - cut.y)
  brush.rotate((quarters * Math.PI) / 2)
  brush.drawImage(picture, -picture.width / 2, -picture.height / 2)
  return canvas
}

export function preview(picture: ImageBitmap, quarters: number, longest: number): HTMLCanvasElement {
  const size = sizeOf(picture, quarters)
  return drawn(picture, quarters, { x: 0, y: 0, ...size }, Math.min(1, longest / Math.max(size.width, size.height)))
}

export function isMoving(media: string, bytes: Uint8Array): boolean {
  const sign = media === 'image/png' || media === 'image/webp' ? MOVING[media] : undefined
  return sign !== undefined && new TextDecoder('latin1').decode(bytes.subarray(0, HEAD)).includes(sign)
}

function encoded(canvas: HTMLCanvasElement, media: string): Promise<Blob> {
  return new Promise((done, fail) => {
    canvas.toBlob((blob) => (blob && blob.type === media ? done(blob) : fail(new Error('this browser cannot write the picture'))), media, QUALITY)
  })
}

const isEmpty = (canvas: HTMLCanvasElement) => canvas.getContext('2d')?.getImageData(canvas.width >> 1, canvas.height >> 1, 1, 1).data[3] === 0

export async function written(bytes: Uint8Array<ArrayBuffer>, media: string, picture: ImageBitmap, { quarters, frame, light }: Change): Promise<Blob> {
  const isJpeg = media === 'image/jpeg'
  if (isJpeg && isAll(frame) && isPlain(light)) return turnedFile(bytes, turnedOn(turnIn(bytes), quarters))
  const size = sizeOf(picture, quarters)
  const cut = cutOf(frame, size.width, size.height)
  const canvas = drawn(picture, quarters, cut)
  if (isJpeg && isEmpty(canvas)) throw new Error('this browser cannot hold the picture')
  lightAll(canvas, light)
  const blob = await encoded(canvas, media)
  return isJpeg ? describedLike(bytes, new Uint8Array(await blob.arrayBuffer()), cut) : blob
}
