import type { SurfaceArea } from '@a-cloud/ui/surface'
import { made } from '../list/parts.ts'
import { drawOpen, hasOwnLook } from './blocks.ts'
import type { Letter, MailData, Paper } from './types.ts'

const PATIENCE = 10_000

type Source = (key: string) => Promise<string>

function letterOf({ head, blocks, pictures }: Letter): HTMLElement {
  const held = made('article', hasOwnLook(blocks) ? 'own' : '')
  const facts = made('dl', '')
  for (const { label, text } of head) facts.append(made('dt', '', label), made('dd', '', text))
  held.append(facts, ...drawOpen(blocks, { follow: () => undefined, keyOf: (number) => pictures[String(number)] ?? '' }))
  return held
}

export function printer(surface: SurfaceArea<MailData>, sourceOf: Source) {
  let printed = 0
  const ready = (image: HTMLImageElement): Promise<void> =>
    sourceOf(image.dataset.key ?? '')
      .then((source) => {
        image.src = source
        return image.decode()
      })
      .catch(() => image.remove())
  return async (paper: Paper | undefined) => {
    if (!paper || paper.at === printed) return
    printed = paper.at
    const sheet = made('section', 'paper')
    sheet.append(made('h1', '', paper.title), ...paper.letters.map(letterOf))
    const pictures = [...sheet.querySelectorAll('img')]
    await Promise.race([Promise.all(pictures.map(ready)), new Promise((resolve) => setTimeout(resolve, PATIENCE))])
    document.body.append(sheet)
    addEventListener('afterprint', () => sheet.remove(), { once: true })
    surface.print()
  }
}
