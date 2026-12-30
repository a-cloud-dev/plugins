import '@a-cloud/ui/surface.css'
import './timeline.css'
import './correct.css'
import { barOf } from './timeline/bar.ts'
import { choosing, type Chosen } from './timeline/chosen.ts'
import { dating, type Dates } from './timeline/dates.ts'
import { gridOf, type Range } from './timeline/grid.ts'
import { aheadOf, aroundSight, calmly, holding, isShort, type Asked } from './timeline/held.ts'
import { makingOf } from './timeline/making.ts'
import { picturing, type Pictures } from './timeline/pictures.ts'
import { savingOf } from './timeline/saving.ts'
import { make, type Area, type Shown } from './timeline/types.ts'
import { viewerOf } from './timeline/viewer.ts'

const PAUSE_MS = 700
const MARKS: Readonly<Record<string, boolean>> = { favourite: true, unfavourite: false }

export default function draw(surface: Area): void {
  const held = holding()
  const scroller = make('main', 'scroller')
  const [bar, viewing, note, choice] = [make('div', 'bar-of-months'), make('div', 'viewer'), make('div', 'note'), make('div', 'choice')]
  viewing.hidden = note.hidden = true
  note.setAttribute('role', 'status')
  document.body.append(scroller, bar, choice, note, viewing)

  let dates: Dates = dating(surface.theme.locale)
  let asked: Asked = { start: 0, most: 360 }
  const names = new Map<number, string>()
  const cellsOf = (from: number, to: number) => Array.from({ length: to - from }, (_, at) => held.at(from + at)).filter((cell) => cell !== undefined)
  const pending: { range?: [number, number] } = {}

  const near = () => {
    const index = viewer.index()
    if (index === undefined) return []
    return [index, index + 1, index - 1].map((at) => held.at(at)).filter((cell) => cell !== undefined).map(({ id }) => id)
  }
  const ask = calmly(PAUSE_MS, ({ start, most }: Asked) => surface.send('sight', { start, most, lens: surface.data.lens, whole: [...new Set([...near(), ...saving.wanted(), ...making.wanted()])].slice(0, 100) }))

  const pictures: Pictures = picturing(surface, () => {
    grid.draw()
    viewer.refresh()
  }, (cell) => making.need(cell))
  const making = makingOf(surface, (cell, picture) => pictures.put(cell, picture), () => ask(asked))
  const onSight = (sight: Range, near: Range) => {
    months.follow()
    pictures.want([...cellsOf(sight.from, sight.to), ...cellsOf(near.from, near.to)])
    const { total, more } = surface.data
    if (isShort(near.to, total, more)) {
      asked = aheadOf(total)
      ask(asked)
      return
    }
    if (near.from === near.to || (!held.misses(near.from, near.to) && isNamed(near.from, near.to))) return
    asked = aroundSight(near.from, near.to, total)
    ask(asked)
  }
  const isNamed = (from: number, to: number) => {
    const files = new Set(surface.files)
    return cellsOf(from, to).every((cell) => files.has(String(cell.id)) || pictures.address(cell) !== undefined)
  }

  addEventListener('keydown', (event) => event.key === 'Escape' && viewing.hidden && chosen.clear())
  const viewer = viewerOf({
    surface,
    root: viewing,
    at: held.at,
    total: () => surface.data.total,
    pictures: () => pictures,
    dates: () => dates,
    words: () => surface.data.words,
    onWant: (index) => {
      asked = aroundSight(index, index + 1, surface.data.total)
      ask(asked)
    },
    onClose: (index) => grid.focus(index),
    onFilm: (cell, video) => making.film(cell, video),
  })
  const addRange = (from: number, to: number) => {
    surface.send('range', { from, to, lens: surface.data.lens })
    pending.range = [from, to]
  }
  const chosen: Chosen = choosing(surface, { place: choice, onChange: () => grid.draw(), onRange: addRange, total: () => surface.data.total })
  const grid = gridOf({
    scroller,
    held,
    pictures: () => pictures,
    chosen: () => chosen,
    dates: () => dates,
    words: () => surface.data.words,
    onSight,
    onOpen: (index) => viewer.open(index),
    onDay: ({ first, count }) => addRange(first, first + count),
  })
  const months = barOf({ root: bar, scroller, dates: () => dates, words: () => surface.data.words })
  const saving = savingOf({ surface, note, nameOf: (id) => names.get(id) ?? String(id), onWant: () => ask(asked) })

  const take = (shown: Shown) => {
    for (const { id, name } of shown.cells) names.set(id, name)
    const kept = grid.anchor()
    const opened = viewer.shown()
    const isNew = held.take(shown)
    if (isNew) {
      grid.lay(shown.days, kept)
      months.lay(grid.layout())
      const index = opened === undefined ? undefined : held.indexOf(opened)
      if (index !== undefined) viewer.move(index)
    } else grid.draw()
    viewer.refresh()
  }
  surface.onData(take)
  surface.onFiles(() => {
    grid.draw()
    viewer.arrived()
    saving.arrived()
    making.arrived()
  })
  surface.onTheme(({ locale }) => {
    dates = dating(locale)
    grid.lay(surface.data.days)
  })
  surface.onMessage(({ type, data }) => {
    if (type === 'range' && Array.isArray(data)) chosen.add(data.filter((id) => typeof id === 'number'))
    if (type === 'corrected' || type === 'uncorrected' || type === 'back') viewer.corrected(type, data)
    if (type === 'clear') chosen.clear()
    if (type === 'save' && Array.isArray(data)) {
      const wanted = data.flatMap((one) => (typeof one === 'object' && one !== null && 'id' in one && 'name' in one ? [{ id: Number(one.id), name: String(one.name) }] : []))
      for (const { id, name } of wanted) names.set(id, name)
      saving.begin(wanted.map(({ id }) => id))
    }
    const mark = MARKS[type]
    if (mark !== undefined && Array.isArray(data)) {
      held.mark(new Set(data.map(Number)), { favourite: mark })
      grid.draw()
      viewer.refresh()
    }
  })
  surface.onFocus(() => (viewing.hidden ? grid.focus() : viewing.focus()))
  take(surface.data)
  if (surface.data.lens === 'area' && surface.data.total === 1) viewer.open(0)
}
