import { useState } from 'react'
import type { Params } from '../../core/session.ts'
import { useWords, type Words } from '../../core/words.ts'
import { Amount } from '../../ui/Amount.tsx'
import type { Choices } from '../../ui/fields.ts'
import { Folds, Picked, Section } from '../../ui/Fold.tsx'
import { Pane } from '../../ui/Pane.tsx'
import { Tick } from '../../ui/Tick.tsx'
import { Typed } from '../../ui/Typed.tsx'
import type { Model } from '../model.ts'
import type { Thing } from '../types.ts'

const POINTS_PER_PIXEL = 0.75
const STILL = ['Line', 'Arrow', 'Equation']

const LEGEND: Choices = [
  ['none', ['None', 'Keine']],
  ['bottom', ['Bottom', 'Unten']],
  ['right', ['Right', 'Rechts']],
  ['top', ['Top', 'Oben']],
  ['left', ['Left', 'Links']],
]
const MOVES: Choices = [
  ['moveAndSize', ['Move and size with cells', 'Von Zellposition und -größe abhängig']],
  ['moveOnly', ['Move, but do not size with cells', 'Nur von Zellposition abhängig']],
  ['absolute', ['Do not move or size with cells', 'Von Zellposition und -größe unabhängig']],
]
const NAMES: Readonly<Record<Thing['kind'], Words>> = {
  chart: ['Format chart', 'Diagramm formatieren'],
  image: ['Format picture', 'Grafik formatieren'],
  shape: ['Format shape', 'Form formatieren'],
  slicer: ['Format slicer', 'Datenschnitt formatieren'],
}

type Part = { model: Model; thing: Thing }

function Charted({ model, thing }: Part) {
  const { chart, id, title } = thing
  if (!chart) return null
  const set = (params: Params) => model.session.run('chart.set', { chart: id, ...params })
  const typed = (key: string, words: Words, value: string | null) => <Typed words={words} value={value ?? ''} readOnly={model.readOnly} onChoose={(text) => set({ [key]: text })} />
  const tick = (key: string, words: Words, on: boolean) => <Tick words={words} on={on} onChange={(next) => void set({ [key]: next })} />
  return (
    <Section part="title" words={['Titles and legend', 'Titel und Legende']}>
      {typed('title', ['Chart title', 'Diagrammtitel'], title)}
      {typed('xTitle', ['Horizontal axis', 'Horizontale Achse'], chart.x)}
      {typed('yTitle', ['Vertical axis', 'Vertikale Achse'], chart.y)}
      <Picked words={['Legend', 'Legende']} value={chart.legend} options={LEGEND} onChoose={(legend) => void set({ legend })} />
      {tick('dataLabels', ['Data labels', 'Datenbeschriftungen'], chart.labels)}
      {tick('gridlines', ['Gridlines', 'Gitternetzlinien'], chart.gridlines)}
      {tick('dataTable', ['Data table', 'Datentabelle'], chart.table)}
    </Section>
  )
}

function Sized({ model, thing }: Part) {
  const { kind, id, frame, turn, moves } = thing
  const [locked, setLocked] = useState(kind === 'image')
  const [, , width, height] = frame
  const run = (command: string, params: Params) => void model.session.run(command, { kind, id, ...params })
  const resize = (own: 'width' | 'height') => (points: number) => {
    const size = points / POINTS_PER_PIXEL
    const other = own === 'width' ? { height: (height * size) / width } : { width: (width * size) / height }
    run('object.move', { [own]: size, ...(locked ? other : {}) })
  }
  const side = (own: 'width' | 'height', words: Words, pixels: number) => <Amount words={words} value={pixels * POINTS_PER_PIXEL} unit="length" step={0.25} least={1} id="object.move" onChoose={resize(own)} />
  return (
    <Section part="size" words={['Size and properties', 'Größe und Eigenschaften']}>
      {side('height', ['Height', 'Höhe'], height)}
      {side('width', ['Width', 'Breite'], width)}
      {kind === 'shape' && !STILL.includes(thing.shape ?? '') ? <Amount words={['Rotation', 'Drehung']} value={turn ?? 0} unit="plain" step={15} least={-360} id="object.move" onChoose={(rotation) => run('object.move', { rotation })} /> : null}
      <Tick words={['Lock aspect ratio', 'Seitenverhältnis sperren']} on={locked} onChange={setLocked} />
      <Picked long words={['When cells change', 'Wenn sich Zellen ändern']} value={moves} options={MOVES} onChoose={(mode) => run('object.setAnchorMode', { mode })} />
    </Section>
  )
}

export function Format({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { chosen, window } = model.state
  const thing = chosen && window?.objects.find(({ kind, id }) => kind === chosen.kind && id === chosen.id)
  return (
    <Pane words={thing ? NAMES[thing.kind] : ['Format', 'Formatieren']} onClose={onClose}>
      {thing && !model.readOnly ? (
        <Folds aim={model.frame.aim} key={`${thing.kind}${thing.id}`}>
          <Charted model={model} thing={thing} />
          <Sized model={model} thing={thing} />
        </Folds>
      ) : (
        <p className="soft">{say(['Select an object to format it.', 'Wähle ein Objekt, um es zu formatieren.'])}</p>
      )}
    </Pane>
  )
}
