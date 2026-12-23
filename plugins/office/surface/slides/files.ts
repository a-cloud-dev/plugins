import type { SlidesSession } from './session.ts'

const PRINT_SCALE = 200 / 72

export async function printed(session: SlidesSession): Promise<HTMLElement> {
  const holder = document.createElement('div')
  holder.className = 'printed'
  const { slides, size } = session.store.get().view
  const [width, height] = size
  const wide = Math.round(width * PRINT_SCALE)
  for (const [index, { hidden }] of slides.entries()) {
    if (hidden) continue
    const picture = await session.drawn('small', wide, index, wide)
    if (!picture) continue
    const canvas = document.createElement('canvas')
    canvas.width = picture.width
    canvas.height = picture.height
    canvas.style.width = `${width}pt`
    canvas.style.height = `${height}pt`
    canvas.getContext('2d')?.putImageData(picture, 0, 0)
    holder.append(canvas)
  }
  const style = document.createElement('style')
  style.textContent = `@page { size: ${width}pt ${height}pt; margin: 0; }`
  holder.append(style)
  return holder
}
