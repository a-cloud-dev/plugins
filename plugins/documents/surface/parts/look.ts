import { icon, type IconName } from '@a-cloud/ui/surface'
import type { Pages, Trouble, Work } from './pages.ts'
import type { Shot } from './shot.ts'

type Word = Trouble | Work | 'empty' | 'empty.text' | 'take' | 'more' | 'choose' | 'done' | 'page' | 'cut' | 'turn' | 'before' | 'after' | 'remove' | 'cancel'
export type Words = Record<Word, string>
export type Acts = { photograph: () => void; choose: () => void; cut: () => void; finish: () => void; leave: () => void }
type Shown = { pages: Pages; words: Words; acts: Acts }

export const made = (name: string, ...inside: (Node | string)[]): HTMLDivElement => {
  const element = document.createElement('div')
  element.className = name
  element.append(...inside)
  return element
}

const pageOf = ({ page }: Words, at: number): string => page.replace(/\{number\}/, String(at + 1))

function button({ pages, words }: Shown, name: Word, look: string, press: () => void): HTMLButtonElement {
  const element = document.createElement('button')
  element.className = `ac-button ${look}`
  element.textContent = words[name]
  element.disabled = pages.work !== null
  element.onclick = press
  return element
}

function tool({ pages, words }: Shown, [name, look]: [Word, IconName], press: () => void, isOff = false): HTMLButtonElement {
  const element = document.createElement('button')
  element.className = 'ac-icon-button ac-large'
  element.title = words[name]
  element.setAttribute('aria-label', words[name])
  element.disabled = isOff || pages.work !== null
  element.dataset['tool'] = name
  element.append(icon(look))
  element.onclick = press
  return element
}

function ways(shown: Shown, name: 'take' | 'more'): HTMLButtonElement[] {
  const isPhone = matchMedia('(pointer: coarse)').matches
  const look = (isMain: boolean) => (isMain && name === 'take' ? 'ac-filled' : '')
  const choose = button(shown, 'choose', look(!isPhone), shown.acts.choose)
  return isPhone ? [button(shown, name, look(true), shown.acts.photograph), choose] : [button(shown, 'cancel', '', shown.acts.leave), choose]
}

function blank(shown: Shown): HTMLElement {
  const title = document.createElement('h2')
  title.textContent = shown.words.empty
  const text = document.createElement('p')
  text.textContent = shown.words['empty.text']
  return made('blank', title, text, made('bar', ...ways(shown, 'take')))
}

function strip({ pages, words }: Shown): HTMLElement {
  const small = ({ address }: Shot, at: number) => {
    const element = document.createElement('button')
    element.setAttribute('aria-label', pageOf(words, at))
    if (at === pages.chosen) element.setAttribute('aria-current', 'true')
    const picture = document.createElement('img')
    picture.src = address
    picture.alt = ''
    element.append(picture, String(at + 1))
    element.onclick = () => pages.choose(at)
    return element
  }
  return made('strip', ...pages.shots.map(small))
}

function sheet(shown: Shown, shot: Shot): HTMLElement[] {
  const { pages, words, acts } = shown
  const picture = document.createElement('img')
  picture.src = shot.address
  picture.alt = pageOf(words, pages.chosen)
  const tools = made(
    'tools',
    tool(shown, ['before', 'arrow-left'], () => pages.move(-1), pages.chosen === 0),
    tool(shown, ['cut', 'margins'], acts.cut),
    tool(shown, ['turn', 'redo'], () => void pages.turn()),
    tool(shown, ['remove', 'trash'], () => pages.remove()),
    tool(shown, ['after', 'arrow-right'], () => pages.move(1), pages.chosen === pages.shots.length - 1),
  )
  tools.setAttribute('role', 'toolbar')
  tools.setAttribute('aria-label', pageOf(words, pages.chosen))
  return [made('room', picture), tools, strip(shown), made('bar', ...ways(shown, 'more'), button(shown, 'done', 'ac-filled', acts.finish))]
}

export function show(area: HTMLElement, shown: Shown): void {
  const held = document.activeElement instanceof HTMLElement ? document.activeElement.dataset['tool'] : undefined
  const { shot, work } = shown.pages
  area.replaceChildren(...(shot ? sheet(shown, shot) : [blank(shown)]))
  area.setAttribute('aria-busy', String(work !== null))
  area.querySelector('[aria-current]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  if (!held) return
  const same = area.querySelector<HTMLButtonElement>(`[data-tool="${held}"]`)
  if (same && !same.disabled) same.focus()
  else area.querySelector<HTMLElement>('[aria-current]')?.focus()
}
