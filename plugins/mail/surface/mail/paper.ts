import type { SurfaceArea } from '@a-cloud/ui/surface'
import { made } from '../list/parts.ts'
import { drawOpen, hasOwnLook } from './blocks.ts'
import type { Letter, MailData, Paper } from './types.ts'

const PATIENCE = 6000
const PAUSE = 100

type Source = (key: string) => Promise<string>

function letterOf({ head, blocks, pictures }: Letter): HTMLElement {
  const held = made('article', hasOwnLook(blocks) ? 'own' : '')
  const facts = made('dl', '')
  for (const { label, text } of head) facts.append(made('dt', '', label), made('dd', '', text))
  held.append(facts, ...drawOpen(blocks, { follow: () => undefined, keyOf: (number) => pictures[String(number)] ?? '' }))
  return held
}

const pause = () => new Promise((resolve) => setTimeout(resolve, PAUSE))
const late = () => new Promise<never>((_, reject) => setTimeout(reject, PATIENCE))

export function printer(surface: SurfaceArea<MailData>, sourceOf: Source) {
  let printed = 0
  const load = async (image: HTMLImageElement) => {
    const key = image.dataset.key ?? ''
    for (let waited = 0; waited < PATIENCE && !surface.files.includes(key); waited += PAUSE) await pause()
    image.src = await sourceOf(key)
    await image.decode()
  }
  return async (paper: Paper | undefined) => {
    if (!paper || paper.at === printed) return
    printed = paper.at
    const sheet = made('section', 'paper')
    sheet.append(made('h1', '', paper.title), ...paper.letters.map(letterOf))
    const missing = ({ alt }: HTMLImageElement) => made('span', 'gone', alt ? `${paper.missing}: ${alt}` : paper.missing)
    const ready = (image: HTMLImageElement) => Promise.race([load(image), late()]).catch(() => image.replaceWith(missing(image)))
    await Promise.all([...sheet.querySelectorAll('img')].map(ready))
    document.body.append(sheet)
    addEventListener('afterprint', () => sheet.remove(), { once: true })
    surface.print()
    surface.send('printed')
  }
}
