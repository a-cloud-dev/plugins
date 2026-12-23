import { ChevronDown } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import type { Params } from '../core/session.ts'
import { useWords, type Words } from '../core/words.ts'
import { useHost } from '../ui/Control.tsx'
import { Popup } from '../ui/Popup.tsx'
import type { Entry } from '../ui/ribbon.ts'
import type { Model } from './model.ts'

export type Area = readonly [x: number, y: number, width: number, height: number]
export type Choice = { key: string; id: string; params: Params; words: Words; on?: boolean; heading?: Words; picture?: ReactNode; area?: Area; named?: boolean }

const WHOLE: Area = [0, 0, 0, 0]

export const around = ({ state }: Model): Area => {
  const place = state.status.shape?.place
  if (!place) return WHOLE
  const wider = Math.max(place.w, place.h * 1.45) * 1.16
  const height = wider / 1.45
  return [place.x + place.w / 2 - wider / 2, place.y + place.h / 2 - height / 2, wider, height]
}

export function Tried({ model, id, params, area = WHOLE, width }: { model: Model; id: string; params: Params; area?: Area; width: number }) {
  const canvas = useRef<HTMLCanvasElement>(null)
  const { session, state } = model
  const { size, revision, slide } = state.view
  const height = Math.round((width * (area[3] || size[1])) / (area[2] || size[0]))
  const sent = JSON.stringify(params)
  useEffect(() => {
    let left = false
    const timer = setTimeout(async () => {
      if (left) return
      const picture = await session.picture(id, params, area, width * Math.min(2, devicePixelRatio))
      if (left || !picture || !canvas.current) return
      canvas.current.width = picture.width
      canvas.current.height = picture.height
      canvas.current.getContext('2d')?.putImageData(picture, 0, 0)
    }, 80)
    return () => {
      left = true
      clearTimeout(timer)
    }
  }, [session, id, sent, area.join(), width, revision, slide])
  return <canvas ref={canvas} aria-hidden style={{ width, height }} />
}

function Card({ model, choice, width, onDone, menu }: { model: Model; choice: Choice; width: number; onDone?: () => void; menu: boolean }) {
  const say = useWords()
  const host = useHost()
  return (
    <button
      type="button"
      className="look"
      role={menu ? 'menuitemradio' : undefined}
      aria-checked={menu ? choice.on === true : undefined}
      aria-pressed={menu ? undefined : choice.on === true}
      title={say(choice.words)}
      aria-label={say(choice.words)}
      disabled={host.off(choice.id)}
      onClick={() => {
        onDone?.()
        model.run({ id: choice.id, params: choice.params, words: choice.words })
      }}
    >
      {choice.picture ?? <Tried model={model} id={choice.id} params={choice.params} area={choice.area} width={width} />}
      {choice.named ? <span style={{ maxWidth: Math.max(width, 64) }}>{say(choice.words)}</span> : null}
    </button>
  )
}

type Sheet = { model: Model; choices: readonly Choice[]; width: number; columns: number; onDone?: () => void; rest?: ReactNode }

export function LookSheet({ model, choices, width, columns, onDone, rest }: Sheet) {
  const say = useWords()
  const parts: { heading?: Words; choices: Choice[] }[] = []
  for (const choice of choices) {
    if (choice.heading || !parts.length) parts.push({ heading: choice.heading, choices: [] })
    parts.at(-1)?.choices.push(choice)
  }
  return (
    <div className="look-sheet">
      {parts.map(({ heading, choices: held }, index) => (
        <section key={index}>
          {heading ? <h4>{say(heading)}</h4> : null}
          <div style={{ gridTemplateColumns: `repeat(${columns}, max-content)` }}>
            {held.map((choice) => (
              <Card key={choice.key} model={model} choice={choice} width={width} onDone={onDone} menu />
            ))}
          </div>
        </section>
      ))}
      {rest}
    </div>
  )
}

export const looks = (sheet: Omit<Sheet, 'onDone' | 'rest'>, key: string): Entry => ({ key, draw: (close) => <LookSheet {...sheet} onDone={close} /> })

type Strip = Sheet & { words: Words; quick?: readonly Choice[] }

export function LookStrip({ words, quick, ...sheet }: Strip) {
  const say = useWords()
  const anchor = useRef<HTMLDivElement>(null)
  const [open, setOpen] = useState(false)
  return (
    <div className="gallery strip" ref={anchor}>
      <div>
        {(quick ?? sheet.choices).slice(0, 16).map((choice) => (
          <Card key={choice.key} model={sheet.model} choice={choice} width={sheet.width} menu={false} />
        ))}
      </div>
      <button type="button" className="opener" aria-haspopup="menu" aria-expanded={open} aria-label={say([`All: ${words[0]}`, `Alle: ${words[1]}`])} onClick={() => setOpen(!open)}>
        <ChevronDown size={12} aria-hidden />
      </button>
      {open ? (
        <Popup anchor={anchor} label={say(words)} onClose={() => setOpen(false)}>
          <LookSheet {...sheet} onDone={() => setOpen(false)} />
        </Popup>
      ) : null}
    </div>
  )
}
