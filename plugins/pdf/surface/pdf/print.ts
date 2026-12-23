import type { Host } from './host.ts'

const PRINT_SCALE = 200 / 72

export async function printed({ session, surface }: Host): Promise<void> {
  const holder = document.createElement('div')
  holder.className = 'printed'
  const { pages } = session.store.get().view
  for (const [page, sheet] of pages.entries()) {
    const picture = await session.pictureOf(page, PRINT_SCALE)
    if (!picture) return
    const canvas = document.createElement('canvas')
    canvas.width = picture.width
    canvas.height = picture.height
    canvas.style.cssText = `width:${sheet.width}pt;height:${sheet.height}pt`
    canvas.getContext('2d')?.drawImage(picture, 0, 0)
    picture.close()
    holder.append(canvas)
  }
  const first = pages[0]
  const size = document.createElement('style')
  size.textContent = first ? `@page { size: ${first.width}pt ${first.height}pt; margin: 0 }` : ''
  holder.append(size)
  document.querySelector('.printed')?.remove()
  document.body.append(holder)
  addEventListener('afterprint', () => holder.remove(), { once: true })
  surface.print()
}
