import type { Area } from '../file/desk.ts'

const LONG = 297
const SHORT = 210
const MARGIN = 10

export function printed(area: Area, sheets: readonly { readonly blob: Blob; readonly w: number; readonly h: number }[]): Promise<void> {
  const holder = document.createElement('div')
  holder.className = 'printed'
  const urls = sheets.map(({ blob }) => URL.createObjectURL(blob))
  sheets.forEach(({ w, h }, at) => {
    const sheet = document.createElement('div')
    const [wide, high] = w >= h ? [LONG, SHORT] : [SHORT, LONG]
    sheet.style.cssText = `page:${w >= h ? 'across' : 'upright'};width:${wide - MARGIN * 2}mm;height:${high - MARGIN * 2 - 1}mm`
    const image = document.createElement('img')
    image.src = urls[at] ?? ''
    sheet.append(image)
    holder.append(sheet)
  })
  document.querySelector('.printed')?.remove()
  document.body.append(holder)
  const clear = (): void => {
    holder.remove()
    urls.forEach((url) => URL.revokeObjectURL(url))
  }
  addEventListener('afterprint', clear, { once: true })
  return Promise.all([...holder.querySelectorAll('img')].map((image) => image.decode().catch(() => undefined))).then(() => area.print())
}
