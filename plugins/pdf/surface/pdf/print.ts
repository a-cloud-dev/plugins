import type { Host } from './host.ts'
import type { SheetInfo } from './model.ts'

const PRINT_SCALE = 200 / 72
const JPEG = 0.92

type Paper = Pick<SheetInfo, 'width' | 'height'>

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

export async function printed({ session, surface }: Host, pages: readonly number[], told: (done: number) => void, stop: AbortSignal): Promise<void> {
  const all = session.store.get().view.pages
  const sheets = pages.flatMap((page) => all[page] ?? [])
  const { names, rules } = papers(sheets)
  const holder = document.createElement('div')
  holder.className = 'printed'
  const addresses: string[] = []
  const clear = () => {
    holder.remove()
    addresses.forEach((address) => URL.revokeObjectURL(address))
  }
  for (const [at, page] of pages.entries()) {
    const picture = await session.pictureOf(page, PRINT_SCALE)
    const blob = picture && !stop.aborted ? await packed(picture) : null
    if (!blob || stop.aborted) return clear()
    const image = new Image()
    addresses.push((image.src = URL.createObjectURL(blob)))
    image.style.cssText = `page:${names[at]};width:${sheets[at]?.width}pt;height:${sheets[at]?.height}pt`
    holder.append(image)
    told(at + 1)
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
