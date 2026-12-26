import type { Format } from '../ui/Export.tsx'
import type { SlidesSession } from './session.ts'

const PRINT_SCALE = 200 / 72

const LETTER = /-(US|CA|MX)$/
const paper = (): string => (LETTER.test(navigator.language) ? 'letter' : 'a4')

export const FORMATS: readonly Format[] = [
  { extension: 'pdf', words: ['A PDF with one page per slide', 'Ein PDF mit einer Seite je Folie'] },
  {
    extension: 'pdf',
    words: ['Handouts with several slides on a page', 'Handzettel mit mehreren Folien je Seite'],
    special: {
      part: ['Handouts', 'Handzettel'],
      choices: {
        words: ['Slides on a page', 'Folien je Seite'],
        start: '3',
        options: [['1', ['1 slide', '1 Folie']], ['2', ['2 slides', '2 Folien']], ['3', ['3 slides with lines', '3 Folien mit Linien']], ['4', ['4 slides', '4 Folien']], ['6', ['6 slides', '6 Folien']], ['9', ['9 slides', '9 Folien']]],
      },
      params: (choice) => ({ layout: 'handouts', perPage: Number(choice), paper: paper() }),
    },
  },
  {
    extension: 'pdf',
    words: ['Notes pages: each slide with its notes', 'Notizenseiten: jede Folie mit ihren Notizen'],
    special: { part: ['Notes', 'Notizen'], params: () => ({ layout: 'notes', paper: paper() }) },
  },
]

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
