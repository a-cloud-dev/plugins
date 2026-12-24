import { useRef, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Palette, type Themed } from '../ui/Colours.tsx'
import { Popup } from '../ui/Popup.tsx'
import type { Entry } from '../ui/ribbon.ts'
import type { Model } from './model.ts'

const SLOTS: readonly (readonly [slot: string, words: Words])[] = [
  ['bg1', ['Background 1', 'Hintergrund 1']],
  ['tx1', ['Text 1', 'Text 1']],
  ['bg2', ['Background 2', 'Hintergrund 2']],
  ['tx2', ['Text 2', 'Text 2']],
  ...[1, 2, 3, 4, 5, 6].map((at) => [`accent${at}`, [`Accent ${at}`, `Akzent ${at}`]] as const),
]
const LIGHT = [80, 60, 40, -25, -50]
const PALE = [-5, -15, -25, -35, -50]
const DEEP = [50, 35, 25, 15, 5]

const luminance = (hex: string): number => (Number.parseInt(hex.slice(0, 2), 16) + Number.parseInt(hex.slice(2, 4), 16) + Number.parseInt(hex.slice(4, 6), 16)) / 765

function mixed(hex: string, by: number): string {
  const channel = (at: number): string => {
    const value = Number.parseInt(hex.slice(at, at + 2), 16)
    const next = by > 0 ? value + (255 - value) * (by / 100) : value * (1 + by / 100)
    return Math.round(next).toString(16).padStart(2, '0').toUpperCase()
  }
  return channel(0) + channel(2) + channel(4)
}

const stepsFor = (hex: string): readonly number[] => (luminance(hex) > 0.93 ? PALE : luminance(hex) < 0.07 ? DEEP : LIGHT)

export function themedRows(colours: readonly string[]): readonly Themed[] {
  const known = SLOTS.flatMap(([slot, words], at) => (colours[at] ? [{ slot, words, hex: colours[at] }] : []))
  const first: Themed = known.map(({ slot, words, hex }) => [slot, hex, words])
  const rest = LIGHT.map((_, row): Themed =>
    known.map(({ slot, words, hex }) => {
      const by = stepsFor(hex)[row] ?? 0
      const [lighter, darker]: [Words, Words] = [[`${words[0]}, ${by} % lighter`, `${words[1]}, ${by} % heller`], [`${words[0]}, ${-by} % darker`, `${words[1]}, ${-by} % dunkler`]]
      return [`${slot}|${by}`, mixed(hex, by), by > 0 ? lighter : darker]
    }),
  )
  return known.length ? [first, ...rest] : []
}

export function colourParam(chosen: string): unknown {
  const [slot, by] = chosen.split('|')
  if (!by) return /^[0-9A-F]{6}$/i.test(chosen) ? `#${chosen}` : chosen
  const amount = Number(by)
  const lumMod = amount > 0 ? 100 - amount : 100 + amount
  return { scheme: slot, lumMod, ...(amount > 0 ? { lumOff: amount } : {}) }
}

export function DeckPalette({ model, none, value = null, onChoose }: { model: Model; none?: Words; value?: string | null; onChoose: (colour: string | null) => void }) {
  const themed = themedRows(model.state.status.colours)
  return <Palette value={value} none={none} themed={themed.length ? themed : undefined} onChoose={onChoose} />
}

export const deckColour = (model: Model, id: string, words: Words, none?: { words: Words; params: Record<string, unknown> }, more: Record<string, unknown> = {}): Entry => ({
  key: `${id}:${JSON.stringify(more)}`,
  draw: (close) => (
    <DeckPalette
      model={model}
      none={none?.words}
      onChoose={(colour) => {
        close()
        model.run({ id, params: colour === null ? none?.params : { color: colourParam(colour), ...more }, words })
      }}
    />
  ),
})

export function DeckSwatch({ model, words, none, shown, onChoose }: { model: Model; words: Words; none?: Words; shown: string | null; onChoose: (colour: unknown) => void }) {
  const say = useWords()
  const anchor = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  return (
    <>
      <button ref={anchor} type="button" className="swatch" aria-haspopup="dialog" aria-expanded={open} aria-label={say(words)} disabled={model.readOnly} onClick={() => setOpen(!open)}>
        <i style={{ background: shown ?? 'transparent' }} />
      </button>
      {open ? (
        <Popup anchor={anchor} label={say(words)} role="dialog" onClose={() => setOpen(false)}>
          <DeckPalette
            model={model}
            none={none}
            onChoose={(colour) => {
              setOpen(false)
              onChoose(colour === null ? null : colourParam(colour))
            }}
          />
        </Popup>
      ) : null}
    </>
  )
}
