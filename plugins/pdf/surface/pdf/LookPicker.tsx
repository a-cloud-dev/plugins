import { Plus } from 'lucide-react'
import { useRef, useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { Popup } from '../ui/Popup.tsx'
import { colourFrom } from './asking.ts'
import { useFrame, useHost, type Looks } from './host.ts'
import type { Look, Tool } from './model.ts'

const OF: Partial<Record<Tool, keyof Looks>> = { highlight: 'highlight', underline: 'underline', strike: 'strike', draw: 'draw', rectangle: 'shape', oval: 'shape', line: 'shape', arrow: 'shape', text: 'text', type: 'type', check: 'type', cross: 'type', dot: 'type', sign: 'sign', distance: 'measure', perimeter: 'measure', area: 'measure' }

export const COLORS: readonly { value: string; words: Words }[] = [
  { value: '#ffd84d', words: ['Yellow', 'Gelb'] },
  { value: '#7ee08a', words: ['Green', 'Grün'] },
  { value: '#8ec5ff', words: ['Light blue', 'Hellblau'] },
  { value: '#ffa3c4', words: ['Pink', 'Rosa'] },
  { value: '#d92d20', words: ['Red', 'Rot'] },
  { value: '#f08c00', words: ['Orange', 'Orange'] },
  { value: '#1f9d55', words: ['Dark green', 'Dunkelgrün'] },
  { value: '#1855ee', words: ['Blue', 'Blau'] },
  { value: '#10246b', words: ['Navy', 'Dunkelblau'] },
  { value: '#1d2433', words: ['Black', 'Schwarz'] },
]

const OTHER: Words = ['Other colour', 'Andere Farbe']

export function Colors({ value, onChange }: { value: string | undefined; onChange: (color: string) => void }) {
  const say = useWords()
  const host = useHost()
  const isOther = value !== undefined && !COLORS.some((color) => color.value === value)
  const other = async () => {
    const chosen = await colourFrom(host, value)
    if (chosen) onChange(chosen)
  }
  return (
    <div className="colors" role="radiogroup" aria-label={say(['Colour', 'Farbe'])}>
      {COLORS.map((color) => (
        <button key={color.value} type="button" role="radio" aria-checked={value === color.value} aria-label={say(color.words)} title={say(color.words)} style={{ background: color.value }} onClick={() => onChange(color.value)} />
      ))}
      <button type="button" role="radio" className="other" aria-checked={isOther} aria-label={say(OTHER)} title={say(OTHER)} style={isOther ? { background: value } : undefined} onClick={() => void other()}>
        {isOther ? null : <Plus size={12} aria-hidden />}
      </button>
    </div>
  )
}

export function lookOf(tool: Tool, looks: Looks): Look {
  const key = OF[tool]
  return key ? looks[key] : {}
}

export function LookPicker() {
  const host = useHost()
  const say = useWords()
  const button = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  const tool = useFrame((frame) => frame.tool)
  const looks = useFrame((frame) => frame.looks)
  const size = useFrame((frame) => frame.size)
  const key = OF[tool]
  if (!key) return null
  const look = looks[key]
  const change = (part: Look) => host.frame.set({ looks: { ...looks, [key]: { ...look, ...part } } })
  return (
    <>
      <button ref={button} type="button" className="control look" title={say(['Colour and width', 'Farbe und Stärke'])} aria-label={say(['Colour and width', 'Farbe und Stärke'])} aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>
        <i style={{ background: look.color }} />
      </button>
      {open ? (
        <Popup anchor={button} label={say(['Colour and width', 'Farbe und Stärke'])} role="dialog" side onClose={() => setOpen(false)}>
          <div className="looks">
            <Colors value={look.color} onChange={(color) => change({ color })} />
            {look.width === undefined ? null : (
              <label>
                <span>{say(['Width', 'Stärke'])}</span>
                <input type="range" min={0.5} max={12} step={0.5} value={look.width} onChange={(event) => change({ width: Number(event.currentTarget.value) })} />
              </label>
            )}
            {key === 'text' || key === 'type' ? (
              <label>
                <span>{say(['Size', 'Größe'])}</span>
                <input type="number" min={4} max={96} value={size} onChange={(event) => host.frame.set({ size: Number(event.currentTarget.value) || 12 })} />
              </label>
            ) : null}
          </div>
        </Popup>
      ) : null}
    </>
  )
}
