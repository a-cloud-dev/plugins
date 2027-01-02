import BinaryBitmap from '@zxing/library/esm/core/BinaryBitmap'
import RGBLuminanceSource from '@zxing/library/esm/core/RGBLuminanceSource'
import HybridBinarizer from '@zxing/library/esm/core/common/HybridBinarizer'
import Code128Reader from '@zxing/library/esm/core/oned/Code128Reader'
import Code39Reader from '@zxing/library/esm/core/oned/Code39Reader'
import QRCodeReader from '@zxing/library/esm/core/qrcode/QRCodeReader'
import type { Pixels } from './corners.ts'

export type Grey = { light: Uint8ClampedArray; width: number; height: number }

const SEPARATOR = 'PATCHT'
const CELL = 8
const DARKER = 56
const FILLED = 14
const SPECKS = 1
const SIDE = 0.08
const EDGE = 0.03
const STRIPS = 12
const ROWS = 4

export function greyOf({ data, width, height }: Pixels): Grey {
  const light = new Uint8ClampedArray(width * height)
  for (let at = 0; at < light.length; at += 1) {
    const from = at * 4
    light[at] = ((data[from] ?? 0) * 306 + (data[from + 1] ?? 0) * 601 + (data[from + 2] ?? 0) * 117) >> 10
  }
  return { light, width, height }
}

function paperOf({ light }: Grey): number {
  const counts = new Uint32Array(256)
  for (const value of light) counts[value] = (counts[value] ?? 0) + 1
  let left = light.length / 2
  return counts.findIndex((count) => (left -= count) <= 0)
}

function darkIn({ light, width }: Grey, left: number, top: number, limit: number): number {
  let dark = 0
  for (let y = top; y < top + CELL; y += 1) {
    for (let x = left; x < left + CELL; x += 1) if ((light[y * width + x] ?? 255) < limit) dark += 1
  }
  return dark
}

export function isEmpty(grey: Grey): boolean {
  const { width, height } = grey
  const limit = paperOf(grey) - DARKER
  if (limit <= 0) return false
  let written = 0
  for (let top = Math.round(height * EDGE); top + CELL <= height * (1 - EDGE); top += CELL) {
    for (let left = Math.round(width * SIDE); left + CELL <= width * (1 - SIDE); left += CELL) {
      if (darkIn(grey, left, top, limit) >= FILLED) written += 1
      if (written > SPECKS) return false
    }
  }
  return true
}

function stripsOf(grey: Grey): Grey[] {
  const { light, width, height } = grey
  const tall = Math.floor(height / STRIPS)
  const strip = (at: number): Grey => ({ light: light.slice(at * tall * width, (at + 2) * tall * width), width, height: 2 * tall })
  return Array.from({ length: STRIPS - 1 }, (_, at) => strip(at))
}

function calmed({ light, width, height }: Grey, across: number, down: number): Grey {
  const [wide, tall] = [Math.floor(width / across), Math.floor(height / down)]
  const next = new Uint8ClampedArray(wide * tall)
  for (let at = 0; at < next.length; at += 1) {
    const [left, top] = [(at % wide) * across, Math.floor(at / wide) * down]
    let sum = 0
    for (let y = top; y < top + down; y += 1) for (let x = left; x < left + across; x += 1) sum += light[y * width + x] ?? 0
    next[at] = sum / (across * down)
  }
  return { light: next, width: wide, height: tall }
}

const turned = ({ light, width, height }: Grey): Grey => {
  const next = new Uint8ClampedArray(light.length)
  for (let y = 0; y < height; y += 1) for (let x = 0; x < width; x += 1) next[x * height + height - 1 - y] = light[y * width + x] ?? 255
  return { light: next, width: height, height: width }
}

type Finder = { decode(image: BinaryBitmap): { getText(): string } }

function said(finder: Finder, { light, width, height }: Grey): string {
  try {
    return finder.decode(new BinaryBitmap(new HybridBinarizer(new RGBLuminanceSource(light, width, height)))).getText()
  } catch {
    return ''
  }
}

const isMark = (text: string): boolean => text.trim().toUpperCase() === SEPARATOR

export function isSeparator(grey: Grey): boolean {
  if ([grey, calmed(grey, 2, 2), calmed(grey, 4, 4)].some((one) => isMark(said(new QRCodeReader(), one)))) return true
  const lines = [new Code128Reader(), new Code39Reader()]
  return [grey, turned(grey)].map((one) => calmed(one, 1, ROWS)).some((one) => stripsOf(one).some((strip) => lines.some((finder) => isMark(said(finder, strip)))))
}
