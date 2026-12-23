import { Ban } from 'lucide-react'
import { useRef, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Popup } from './Popup.tsx'
import { Form } from './Form.tsx'

const THEME = ['FFFFFF', '000000', 'E8E8E8', '0E2841', '156082', 'E97132', '196B24', '0F9ED5', 'A02B93', '4EA72E']
const SHADES = [0.8, 0.6, 0.4, -0.25, -0.5]
export const STANDARD: readonly (readonly [string, Words])[] = [
  ['C00000', ['Dark red', 'Dunkelrot']],
  ['FF0000', ['Red', 'Rot']],
  ['FFC000', ['Orange', 'Orange']],
  ['FFFF00', ['Yellow', 'Gelb']],
  ['92D050', ['Light green', 'Hellgrün']],
  ['00B050', ['Green', 'Grün']],
  ['00B0F0', ['Light blue', 'Hellblau']],
  ['0070C0', ['Blue', 'Blau']],
  ['002060', ['Dark blue', 'Dunkelblau']],
  ['7030A0', ['Purple', 'Lila']],
]

const channel = (value: number): string => Math.round(Math.min(255, Math.max(0, value))).toString(16).padStart(2, '0').toUpperCase()

export function shaded(hex: string, by: number): string {
  const parts = [0, 2, 4].map((at) => Number.parseInt(hex.slice(at, at + 2), 16))
  const light = parts.reduce((sum, part) => sum + part, 0) / 3
  if (light > 240) return parts.map((part) => channel(part * (1 - 0.05 - (SHADES.indexOf(by) + 0) * 0.1))).join('')
  if (light < 15) return parts.map(() => channel(255 * (0.5 - SHADES.indexOf(by) * 0.1))).join('')
  return parts.map((part) => channel(by > 0 ? part + (255 - part) * by : part * (1 + by))).join('')
}

export type Themed = readonly (readonly [value: string, hex: string, words: Words])[]
type Props = { onChoose: (colour: string | null) => void; none?: Words; value: string | null; themed?: readonly Themed[] }

export function Palette({ onChoose, none, value, themed }: Props) {
  const say = useWords()
  const [recent, setRecent] = useState<string>(value && value !== 'auto' ? value : '5E6AD2')
  const chip = (colour: string, label: string, sent = colour) => <button key={label + sent} type="button" role="menuitemradio" aria-checked={value === sent} className="chip" style={{ background: `#${colour}` }} title={label} aria-label={label} onClick={() => onChoose(sent)} />
  return (
    <div className="palette">
      {none ? (
        <button type="button" className="entry" role="menuitem" onClick={() => onChoose(null)}>
          <i>
            <Ban size={16} aria-hidden />
          </i>
          <span>{say(none)}</span>
        </button>
      ) : null}
      <h4>{say(['Theme colours', 'Designfarben'])}</h4>
      {themed ? null : <div>{THEME.map((colour) => chip(colour, `#${colour}`))}</div>}
      {themed
        ? themed.map((row, index) => <div key={index}>{row.map(([sent, hex, words]) => chip(hex, say(words), sent))}</div>)
        : SHADES.map((by) => <div key={by}>{THEME.map((colour) => chip(shaded(colour, by), `#${shaded(colour, by)}`))}</div>)}
      <h4>{say(['Standard colours', 'Standardfarben'])}</h4>
      <div>{STANDARD.map(([colour, words]) => chip(colour, say(words)))}</div>
      <Form
        onSend={() => {
          onChoose(recent)
        }}
      >
        <input type="color" value={`#${recent}`} aria-label={say(['Own colour', 'Eigene Farbe'])} onChange={(event) => setRecent(event.currentTarget.value.slice(1).toUpperCase())} />
        <button type="button" data-send>{say(['Use this colour', 'Diese Farbe nehmen'])}</button>
      </Form>
    </div>
  )
}

export function ColourButton({ words, value, none, onChange }: { words: Words; value: string | null; none?: Words; onChange: (colour: string | null) => void }) {
  const say = useWords()
  const anchor = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  return (
    <>
      <button ref={anchor} type="button" className="swatch" aria-haspopup="menu" aria-expanded={open} aria-label={say(words)} onClick={() => setOpen(!open)}>
        <i style={{ background: value ? `#${value}` : 'transparent' }} />
      </button>
      {open ? (
        <Popup anchor={anchor} label={say(words)} onClose={() => setOpen(false)}>
          <Palette
            value={value}
            none={none}
            onChoose={(colour) => {
              setOpen(false)
              onChange(colour)
            }}
          />
        </Popup>
      ) : null}
    </>
  )
}
