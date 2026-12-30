import { type Corners, cornersOf, isSound, type Pixels, WHOLE } from './corners.ts'
import { flattened } from './flat.ts'
import type { Leaf } from './pdf.ts'

const LONGEST = 3000
const LOOK = 400
const KEPT = 0.92
const GOOD = 0.8

export type Shot = { id: number; photo: Blob; corners: Corners; found: Corners; turns: number; leaf: Leaf; address: string }

type Room = { canvas: HTMLCanvasElement; paint: CanvasRenderingContext2D }

function roomOf(width: number, height: number): Room {
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  const paint = canvas.getContext('2d', { willReadFrequently: true })
  if (!paint) throw new Error('no canvas')
  return { canvas, paint }
}

function drawn(picture: ImageBitmap, longest: number): Room {
  const scale = Math.min(1, longest / Math.max(picture.width, picture.height))
  const room = roomOf(Math.max(1, Math.round(picture.width * scale)), Math.max(1, Math.round(picture.height * scale)))
  room.paint.fillStyle = '#fff'
  room.paint.fillRect(0, 0, room.canvas.width, room.canvas.height)
  room.paint.imageSmoothingQuality = 'high'
  room.paint.drawImage(picture, 0, 0, room.canvas.width, room.canvas.height)
  return room
}

const dotsOf = ({ canvas, paint }: Room): Pixels => paint.getImageData(0, 0, canvas.width, canvas.height)

const jpegOf = ({ canvas }: Room, quality: number): Promise<Blob> =>
  new Promise((done, failed) => canvas.toBlob((blob) => (blob ? done(blob) : failed(new Error('no picture'))), 'image/jpeg', quality))

const letGo = ({ canvas }: Room): void => {
  canvas.width = 0
  canvas.height = 0
}

function turned(from: Pixels, turns: number): Room {
  const flat = roomOf(from.width, from.height)
  const image = flat.paint.createImageData(from.width, from.height)
  image.data.set(from.data)
  flat.paint.putImageData(image, 0, 0)
  if (turns === 0) return flat
  const isLying = turns % 2 === 1
  const room = isLying ? roomOf(from.height, from.width) : roomOf(from.width, from.height)
  room.paint.translate(room.canvas.width / 2, room.canvas.height / 2)
  room.paint.rotate((turns * Math.PI) / 2)
  room.paint.drawImage(flat.canvas, -from.width / 2, -from.height / 2)
  letGo(flat)
  return room
}

async function leafOf(dots: Pixels, corners: Corners, turns: number): Promise<{ leaf: Leaf; address: string }> {
  const room = turned(flattened(dots, isSound(corners) ? corners : WHOLE), turns)
  const { width, height } = room.canvas
  const blob = await jpegOf(room, GOOD)
  letGo(room)
  return { leaf: { jpeg: new Uint8Array(await blob.arrayBuffer()), width, height }, address: URL.createObjectURL(blob) }
}

export async function shotOf(id: number, file: Blob): Promise<Shot> {
  const picture = await createImageBitmap(file)
  const small = drawn(picture, LOOK)
  const found = cornersOf(dotsOf(small))
  letGo(small)
  const room = drawn(picture, LONGEST)
  picture.close()
  const photo = await jpegOf(room, KEPT)
  const dots = dotsOf(room)
  letGo(room)
  return { id, photo, corners: found, found, turns: 0, ...(await leafOf(dots, found, 0)) }
}

export async function changed(shot: Shot, corners: Corners, turns: number): Promise<Shot> {
  const picture = await createImageBitmap(shot.photo)
  const room = drawn(picture, LONGEST)
  picture.close()
  const dots = dotsOf(room)
  letGo(room)
  const next = { ...shot, corners, turns, ...(await leafOf(dots, corners, turns)) }
  URL.revokeObjectURL(shot.address)
  return next
}
