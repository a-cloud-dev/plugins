import type { Host } from './host.ts'
import { imposed, type Layout, type Paper } from './imposing.ts'

const PRINT_SCALE = 200 / 72
const JPEG = 0.92

export function papers(sheets: readonly Paper[]): { names: string[]; rules: string } {
  const sizes = sheets.map(({ width, height }) => `${width}pt ${height}pt`)
  const known = [...new Set(sizes)]
  return { names: sizes.map((size) => `sheet${known.indexOf(size)}`), rules: known.map((size, at) => `@page sheet${at} { size: ${size}; margin: 0 }`).join('\n') }
}

async function packed(picture: ImageBitmap): Promise<Blob | null> {
  const canvas = document.createElement('canvas')
  canvas.width = picture.width
  canvas.height = picture.height
  canvas.getContext('2d')?.drawImage(picture, 0, 0)
  picture.close()
  return new Promise((resolve) => canvas.toBlob(resolve, 'image/jpeg', JPEG))
}

export type Order = { pages: readonly number[]; layout: Layout }

function sheetOf(name: string, { width, height }: Paper): HTMLElement {
  const sheet = document.createElement('div')
  sheet.style.cssText = `page:${name};width:${width}pt;height:${height}pt`
  return sheet
}

export async function printed({ session, surface }: Host, { pages, layout }: Order, told: (done: number) => void, stop: AbortSignal): Promise<void> {
  const all = session.store.get().view.pages
  const sheets = imposed(
    pages.flatMap((page) => (all[page] ? [{ page, width: all[page].width, height: all[page].height }] : [])),
    layout,
  )
  const { names, rules } = papers(sheets.map(({ paper }) => paper))
  const holder = document.createElement('div')
  holder.className = 'printed'
  const addresses: string[] = []
  const clear = () => {
    holder.remove()
    addresses.forEach((address) => URL.revokeObjectURL(address))
  }
  let done = 0
  for (const [at, { paper, placed }] of sheets.entries()) {
    const sheet = sheetOf(names[at] ?? '', paper)
    holder.append(sheet)
    for (const { page, left, top, width, height } of placed) {
      const picture = await session.pictureOf(page, (PRINT_SCALE * width) / (all[page]?.width ?? width))
      const blob = picture && !stop.aborted ? await packed(picture) : null
      if (!blob || stop.aborted) return clear()
      const image = new Image()
      addresses.push((image.src = URL.createObjectURL(blob)))
      image.style.cssText = `left:${left}pt;top:${top}pt;width:${width}pt;height:${height}pt`
      sheet.append(image)
      told((done += 1))
    }
  }
  const style = document.createElement('style')
  style.textContent = rules
  holder.append(style)
  document.querySelector('.printed')?.remove()
  document.body.append(holder)
  await Promise.all([...holder.querySelectorAll('img')].map((image) => image.decode().catch(() => undefined)))
  addEventListener('afterprint', clear, { once: true })
  surface.print()
}
