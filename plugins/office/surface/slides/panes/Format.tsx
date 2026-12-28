import { useState } from 'react'
import type { Params } from '../../core/session.ts'
import { useWords, type Words } from '../../core/words.ts'
import { Amount } from '../../ui/Amount.tsx'
import { Folds, Label, Picked, Section } from '../../ui/Fold.tsx'
import { Pane } from '../../ui/Pane.tsx'
import { Tick } from '../../ui/Tick.tsx'
import { Typed } from '../../ui/Typed.tsx'
import { DeckSwatch } from '../colours.tsx'
import type { Model } from '../model.ts'
import { DASHES } from '../tabs/shape.tsx'
import { isFrame, type Body, type Chosen } from '../types.ts'

type Paint = { kind: string; color?: Coloured; stops?: readonly unknown[]; alpha?: number | null } | null | undefined
type Coloured = { base: { kind: string; rgb?: { r: number; g: number; b: number }; slot?: string }; mods?: readonly unknown[] }

const SLOTS = ['bg1', 'tx1', 'bg2', 'tx2', 'accent1', 'accent2', 'accent3', 'accent4', 'accent5', 'accent6']

function shownColour(colour: Coloured | undefined, colours: readonly string[]): string | null {
  const { rgb, slot } = colour?.base ?? {}
  if (rgb) return `rgb(${rgb.r} ${rgb.g} ${rgb.b})`
  const hex = slot ? colours[SLOTS.indexOf(slot)] : undefined
  if (!hex) return null
  const mods = (colour?.mods ?? []) as readonly { op: string; val: number }[]
  const share = (op: string) => (mods.find((mod) => mod.op === op)?.val ?? (op === 'lumMod' ? 100000 : 0)) / 1000
  return share('lumOff') ? `color-mix(in srgb, white ${share('lumOff')}%, #${hex})` : `color-mix(in srgb, #${hex} ${share('lumMod')}%, black)`
}

type Part = { model: Model; shape: Chosen; send: (id: string, params: Params) => void }

const HUES: Words = ['Colour', 'Farbe']
const FILLS: readonly (readonly [string, Words])[] = [
  ['none', ['No fill', 'Keine Füllung']],
  ['solid', ['Solid fill', 'Einfarbige Füllung']],
  ['gradient', ['Gradient fill', 'Farbverlauf']],
  ['picture', ['Picture fill', 'Bildfüllung']],
]
const TURNS: readonly (readonly [string, Words])[] = [
  ['90', ['Downwards', 'Nach unten']],
  ['0', ['To the right', 'Nach rechts']],
  ['45', ['Diagonal', 'Diagonal']],
  ['radial', ['From the centre', 'Von der Mitte']],
]

function Filling({ model, shape, send }: Part) {
  const fill = shape.data.fill as Paint
  const { colours } = model.state.status
  const [ends, setEnds] = useState<readonly [unknown, unknown]>(['accent1', 'bg1'])
  const [turn, setTurn] = useState('90')
  const gradient = (from: unknown, to: unknown, way: string) => send('shape.fill', { gradient: { stops: [[0, from], [1, to]], ...(way === 'radial' ? { kind: 'radial' } : { kind: 'linear', angle: Number(way) }) } })
  const kind = fill?.kind ?? 'solid'
  return (
    <Section words={['Fill', 'Füllung']}>
      <Picked
        words={['Kind', 'Art']}
        value={kind}
        options={FILLS}
        onChoose={(next) => {
          if (next === 'none') send('shape.fill', { none: true })
          if (next === 'solid') send('shape.fill', { color: 'accent1' })
          if (next === 'gradient') gradient(ends[0], ends[1], turn)
          if (next === 'picture') model.run({ id: 'ui.fillPicture', words: ['Picture', 'Bild'] })
        }}
      />
      {kind === 'gradient' ? (
        <>
          <Picked words={['Direction', 'Richtung']} value={turn} options={TURNS} onChoose={(way) => (setTurn(way), gradient(ends[0], ends[1], way))} />
          {([0, 1] as const).map((at) => (
            <div key={at} className="line">
              <Label words={at ? ['To', 'Bis'] : ['From', 'Von']} />
              <DeckSwatch
                model={model}
                words={at ? ['To', 'Bis'] : ['From', 'Von']}
                shown={endColour(fill, at, colours)}
                onChoose={(colour) => {
                  const next: readonly [unknown, unknown] = at ? [ends[0], colour] : [colour, ends[1]]
                  setEnds(next)
                  gradient(next[0], next[1], turn)
                }}
              />
            </div>
          ))}
        </>
      ) : kind === 'solid' ? (
        <div className="line">
          <Label words={HUES} />
          <DeckSwatch model={model} words={['Fill colour', 'Füllfarbe']} none={['No fill', 'Keine Füllung']} shown={shownColour(fill?.color, colours)} onChoose={(color) => send('shape.fill', color === null ? { none: true } : { color })} />
        </div>
      ) : null}
    </Section>
  )
}

function endColour(fill: Paint, at: 0 | 1, colours: readonly string[]): string | null {
  const stop = at ? fill?.stops?.at(-1) : fill?.stops?.[0]
  const colour = Array.isArray(stop) ? stop[1] : (stop as { color?: Coloured } | undefined)?.color
  return shownColour(colour as Coloured | undefined, colours)
}

const ENDS: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Ohne']],
  ['triangle', ['Arrow', 'Pfeil']],
  ['arrow', ['Open arrow', 'Offener Pfeil']],
  ['stealth', ['Stealth arrow', 'Pfeilspitze']],
  ['diamond', ['Diamond', 'Raute']],
  ['oval', ['Circle', 'Kreis']],
]

function Outlined({ model, shape, send }: Part) {
  const line = shape.data.line as (Chosen['data']['line'] & { head?: { kind?: string } | string | null; tail?: { kind?: string } | string | null }) | null
  const end = (held: { kind?: string } | string | null | undefined) => (typeof held === 'string' ? held : (held?.kind ?? 'none'))
  return (
    <Section words={['Line', 'Linie']}>
      <div className="line">
        <Label words={HUES} />
        <DeckSwatch model={model} words={['Line colour', 'Linienfarbe']} none={['No line', 'Keine Linie']} shown={shownColour((line?.fill as Paint)?.color, model.state.status.colours)} onChoose={(color) => send('shape.line', color === null ? { none: true } : { color })} />
      </div>
      <Amount words={['Width', 'Breite']} value={line?.width ?? 0} unit="pt" step={0.25} least={0} id="shape.line" onChoose={(width) => send('shape.line', { width })} />
      <Picked words={['Dashes', 'Strichtyp']} value={line?.dash ?? 'solid'} options={DASHES} onChoose={(dash) => send('shape.line', { dash })} />
      {shape.is === 'connector' ? (
        <>
          <Picked words={['Start', 'Anfang']} value={end(line?.head)} options={ENDS} onChoose={(head) => send('shape.line', { head })} />
          <Picked words={['End', 'Ende']} value={end(line?.tail)} options={ENDS} onChoose={(tail) => send('shape.line', { tail })} />
        </>
      ) : null}
    </Section>
  )
}

const SHADOWS: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Ohne']],
  ['outer', ['Outer', 'Außen']],
  ['inner', ['Inner', 'Innen']],
  ['perspective', ['Perspective', 'Perspektivisch']],
]
const MIRRORS: readonly (readonly [string, Words])[] = [
  ['none', ['None', 'Ohne']],
  ['tight', ['Tight', 'Eng']],
  ['half', ['Half', 'Halb']],
  ['full', ['Full', 'Vollständig']],
]

type Effects = { outerShadow?: unknown; innerShadow?: unknown; glow?: { radius?: number } | null; softEdge?: number | null; reflection?: unknown } | null

function Shining({ shape, send }: Part) {
  const effects = (shape.data as { effects?: Effects }).effects
  return (
    <Section words={['Effects', 'Effekte']} open={false}>
      <Picked words={['Shadow', 'Schatten']} value={effects?.innerShadow ? 'inner' : effects?.outerShadow ? 'outer' : 'none'} options={SHADOWS} onChoose={(shadow) => send('shape.effects', { shadow })} />
      <Picked words={['Reflection', 'Spiegelung']} value={effects?.reflection ? 'half' : 'none'} options={MIRRORS} onChoose={(reflection) => send('shape.effects', { reflection })} />
      <Amount words={['Glow', 'Leuchten']} value={effects?.glow?.radius ?? 0} unit="pt" step={1} least={0} id="shape.effects" onChoose={(radius) => send('shape.effects', { glow: radius ? { color: 'accent1', radius } : 'none' })} />
      <Amount words={['Soft edges', 'Weiche Kanten']} value={effects?.softEdge ?? 0} unit="pt" step={1} least={0} id="shape.effects" onChoose={(softEdges) => send('shape.effects', { softEdges })} />
    </Section>
  )
}

function Placed({ shape, send }: Part) {
  const { place } = shape
  const [locked, setLocked] = useState(shape.is === 'picture')
  const set = (key: string, value: number) => send('shape.sizePosition', { ids: [shape.data.id], [key]: value, lockAspect: locked && (key === 'w' || key === 'h') })
  const field = (key: 'x' | 'y' | 'w' | 'h', words: Words) => <Amount words={words} value={place[key]} unit="length" step={0.25} least={key === 'w' || key === 'h' ? 0 : -10000} id="shape.sizePosition" onChoose={(value) => set(key, value)} />
  return (
    <Section part="size" words={['Size and position', 'Größe und Position']}>
      {field('h', ['Height', 'Höhe'])}
      {field('w', ['Width', 'Breite'])}
      {isFrame(shape) ? null : <Amount words={['Rotation', 'Drehung']} value={place.rot} unit="plain" step={15} least={-3600} id="shape.sizePosition" onChoose={(rot) => set('rot', rot)} />}
      <Tick words={['Lock aspect ratio', 'Seitenverhältnis sperren']} on={locked} onChange={setLocked} />
      {field('x', ['From the left', 'Von links'])}
      {field('y', ['From the top', 'Von oben'])}
    </Section>
  )
}

function Charted({ model, shape }: Part) {
  const { kind, id } = shape.data
  if (kind.type !== 'chart') return null
  return (
    <Section part="title" words={['Chart', 'Diagramm']}>
      <Typed words={['Chart title', 'Diagrammtitel']} value={kind.title ?? ''} readOnly={model.readOnly} onChoose={(title) => model.session.run('chart.options', { id, title: title || null })} />
    </Section>
  )
}

const NAMES: Readonly<Record<string, Words>> = {
  picture: ['Format picture', 'Grafik formatieren'],
  chart: ['Format chart', 'Diagramm formatieren'],
  table: ['Format table', 'Tabelle formatieren'],
}

const FITS: readonly (readonly [string, Words])[] = [
  ['none', ['Do not autofit', 'Größe nicht automatisch anpassen']],
  ['shrink', ['Shrink text on overflow', 'Text bei Überlauf verkleinern']],
  ['resize', ['Resize shape to fit text', 'Form an Text anpassen']],
]
const FIT_NAMES: Readonly<Record<string, string>> = { normal: 'shrink', shape: 'resize' }
const ANCHORS: readonly (readonly [string, Words])[] = [
  ['top', ['Top', 'Oben']],
  ['middle', ['Middle', 'Mitte']],
  ['bottom', ['Bottom', 'Unten']],
]

function Written({ body, send }: { body: Body; send: Part['send'] }) {
  const edge = (key: 'left' | 'top' | 'right' | 'bottom', value: number | null, words: Words) => <Amount words={words} value={value ?? (key === 'left' || key === 'right' ? 7.2 : 3.6)} unit="length" step={0.1} least={0} id="format.margins" onChoose={(next) => send('format.margins', { [key]: next })} />
  const fit = body.autofit?.kind ?? 'none'
  return (
    <Section words={['Text box', 'Textfeld']} open={false}>
      <Picked words={['Align', 'Ausrichten']} value={body.anchor ?? 'top'} options={ANCHORS} onChoose={(anchor) => send('format.anchor', { anchor })} />
      <Picked words={['Fitting', 'Anpassen']} value={FIT_NAMES[fit] ?? fit} options={FITS} onChoose={(mode) => send('format.autofit', { mode })} />
      <Tick words={['Wrap text in shape', 'Text in Form umbrechen']} on={body.wrap !== false} onChange={(on) => send('format.wrap', { on })} />
      {edge('left', body.insetL, ['Left margin', 'Linker Rand'])}
      {edge('right', body.insetR, ['Right margin', 'Rechter Rand'])}
      {edge('top', body.insetT, ['Top margin', 'Oberer Rand'])}
      {edge('bottom', body.insetB, ['Bottom margin', 'Unterer Rand'])}
    </Section>
  )
}

export function Format({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { shape } = model.state.status
  const send = (id: string, params: Params) => model.readOnly || model.run({ id, params, words: ['Format', 'Formatieren'] })
  const part = shape && { model, shape, send }
  const framed = !!shape && isFrame(shape)
  const filled = shape && !framed && !['picture', 'video', 'audio', 'connector'].includes(shape.is)
  return (
    <Pane words={NAMES[shape?.is ?? ''] ?? ['Format shape', 'Form formatieren']} onClose={onClose}>
      {part ? (
        <Folds aim={model.frame.aim} key={part.shape.data.id}>
          <Charted {...part} />
          {filled ? <Filling {...part} /> : null}
          {framed ? null : <Outlined {...part} />}
          {framed ? null : <Shining {...part} />}
          <Placed {...part} />
          {part.shape.data.text && !framed ? <Written body={part.shape.data.text.body} send={send} /> : null}
        </Folds>
      ) : (
        <p className="soft">{say(['Select an object to format it.', 'Wähle ein Objekt, um es zu formatieren.'])}</p>
      )}
    </Pane>
  )
}
