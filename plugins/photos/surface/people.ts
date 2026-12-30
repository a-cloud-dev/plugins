import '@a-cloud/ui/surface.css'
import './people.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { cropOf, type Region } from './people/crop.ts'
import { make } from './timeline/types.ts'

type Person = Region & { id: number; name: string; hidden: boolean; count: number; photo: number; version: string }
type Words = Record<'unnamed' | 'pictures' | 'picture' | 'question' | 'yes' | 'no' | 'none' | 'looking' | 'tonight', string>
type Shown = { people: Person[]; alike: { one: Person; other: Person } | null; ready: boolean; waiting: string; nightly: boolean; words: Words }

const PARTS = ['finder', 'knower']
const SIDE = 112

async function learn(surface: SurfaceArea<Shown>): Promise<void> {
  try {
    const ids = await Promise.all(
      PARTS.map(async (name) => {
        const answer = await fetch(new URL(`${name}.bin`, surface.assets))
        if (!answer.ok) throw new Error(name)
        return surface.upload(`${name}.bin`, await answer.blob())
      }),
    )
    surface.send('learned', ids)
  } catch {
    surface.send('failed', null)
  }
}

export default function draw(surface: SurfaceArea<Shown>): void {
  const [waiting, question, grid] = [make('p', 'waiting'), make('section', 'question'), make('div', 'people')]
  waiting.setAttribute('role', 'status')
  document.body.append(waiting, question, grid)
  const pictures = new Map<string, Promise<ImageBitmap>>()
  let isLearning = false

  const pictureOf = ({ photo, version }: Person) => {
    const key = `${photo}.${version}`
    const known = pictures.get(key)
    if (known) return known
    const loading = surface.read(String(photo)).then((bytes) => createImageBitmap(new Blob([bytes])))
    loading.catch(() => pictures.delete(key))
    pictures.set(key, loading)
    return loading
  }
  const faceOf = (person: Person): HTMLCanvasElement => {
    const canvas = make('canvas', 'face')
    canvas.width = canvas.height = SIDE * Math.min(2, Math.ceil(devicePixelRatio))
    canvas.setAttribute('aria-hidden', 'true')
    const paint = async () => {
      if (!surface.files.includes(String(person.photo))) return
      const picture = await pictureOf(person)
      const { left, top, side } = cropOf(person, picture)
      canvas.getContext('2d')?.drawImage(picture, left, top, side, side, 0, 0, canvas.width, canvas.height)
    }
    paint().catch(() => canvas.classList.add('lost'))
    return canvas
  }
  const cardOf = (person: Person) => {
    const { words } = surface.data
    const count = person.count === 1 ? words.picture : words.pictures.replace('{n}', person.count.toLocaleString(surface.theme.locale))
    const card = make('button', person.hidden ? 'person hidden-one' : 'person', faceOf(person), make('span', person.name ? 'name' : 'name unnamed', person.name || words.unnamed), make('span', 'count', count))
    card.type = 'button'
    card.addEventListener('click', () => surface.send('open', person.id))
    return card
  }
  const ask = ({ alike, words }: Shown) => {
    question.replaceChildren()
    question.hidden = alike === null
    if (!alike) return
    const answer = (same: boolean) => () => {
      question.hidden = true
      surface.send('same', { one: alike.one.id, other: alike.other.id, same })
    }
    const [yes, no] = [make('button', 'ac-button ac-filled', words.yes), make('button', 'ac-button', words.no)]
    yes.addEventListener('click', answer(true))
    no.addEventListener('click', answer(false))
    const names = [alike.one.name, alike.other.name].filter(Boolean).join(' · ')
    question.append(make('div', 'both', faceOf(alike.one), faceOf(alike.other)), make('div', 'asked', make('h2', '', words.question), ...(names ? [make('p', '', names)] : []), make('div', 'answers', yes, no)))
  }
  const take = (shown: Shown) => {
    const at = Array.prototype.indexOf.call(grid.children, document.activeElement)
    waiting.textContent = shown.waiting
    waiting.hidden = shown.waiting === ''
    ask(shown)
    grid.replaceChildren(...shown.people.map(cardOf))
    if (shown.people.length === 0) grid.append(make('p', 'nobody', shown.waiting === '' && shown.ready ? shown.words.none : shown.nightly ? shown.words.tonight : shown.words.looking))
    const focused = grid.children[at]
    if (focused instanceof HTMLElement) focused.focus()
    if (!shown.ready && !isLearning) {
      isLearning = true
      void learn(surface)
    }
  }
  surface.onData(take)
  surface.onFiles(() => take(surface.data))
  surface.onTheme(() => take(surface.data))
  surface.onFocus(() => document.querySelector('button')?.focus())
  take(surface.data)
}
