import { useEffect, useMemo, useState } from 'react'
import type { Words } from '../core/words.ts'
import { useWords } from '../core/words.ts'
import type { SlidesSession } from './session.ts'
import { SHAPE_KINDS, shapeWords } from './names/shapes.ts'
import { SIGN_KINDS, signWords } from './names/signs.ts'

type Shape = { name: string; label: string; category: string; paths: readonly string[] }
type Sign = { name: string; label: string; category: string; path: string }

const held = new WeakMap<SlidesSession, Map<string, Promise<unknown>>>()

export function once<T>(session: SlidesSession, method: string): Promise<T> {
  const known = held.get(session) ?? new Map<string, Promise<unknown>>()
  held.set(session, known)
  const found = known.get(method) ?? session.engine.call(method)
  known.set(method, found)
  return found as Promise<T>
}

function useOnce<T>(session: SlidesSession, method: string): readonly T[] {
  const [list, setList] = useState<readonly T[]>([])
  useEffect(() => void once<readonly T[]>(session, method).then(setList), [session, method])
  return list
}

function grouped<T extends { category: string }>(list: readonly T[]): readonly (readonly [string, readonly T[]])[] {
  const kinds = [...new Set(list.map(({ category }) => category))]
  return kinds.map((kind) => [kind, list.filter(({ category }) => category === kind)])
}

function Drawn({ shape }: { shape: Shape }) {
  const open = shape.category === 'Lines' || /Bracket|Brace|^arc$/.test(shape.name)
  return (
    <svg width={22} height={18} viewBox={shape.category === 'Callouts' ? '-5 -2 30 25' : '-1.5 -1.5 23 19'} aria-hidden>
      {shape.paths.map((path, index) => (
        <path key={index} d={path} fill={open ? 'none' : 'color-mix(in srgb, var(--tint) 12%, transparent)'} stroke="currentColor" strokeWidth={1.1} />
      ))}
    </svg>
  )
}

const DRAWN: readonly (readonly [string, Words, string])[] = [
  ['freeform', ['Freeform: shape', 'Freihandform: Form'], 'M1 13 L6 3 L12 9 L19 2 L17 15 Z'],
  ['curve', ['Curve', 'Kurve'], 'M1 12 C5 0 9 0 11 8 S17 15 19 4'],
  ['scribble', ['Freeform: scribble', 'Freihandform: Skizze'], 'M1 10 C3 2 6 2 6 8 S9 14 11 7 S15 3 15 9 S18 12 19 6'],
]

type Props = { session: SlidesSession; onChoose: (preset: string, words: Words) => void; drawing?: boolean }

export function ShapeSheet({ session, onChoose, drawing = true }: Props) {
  const say = useWords()
  const shapes = useOnce<Shape>(session, 'shapes')
  const kinds = useMemo(() => grouped(shapes.filter(({ category }) => drawing || (category !== 'Lines' && category !== 'Action Buttons'))), [shapes, drawing])
  return (
    <div className="shape-sheet">
      {kinds.map(([kind, list]) => (
        <section key={kind}>
          <h4>{say(SHAPE_KINDS[kind] ?? [kind, kind])}</h4>
          <div>
            {list.map((shape) => {
              const words = shapeWords(shape.name, shape.label)
              return (
                <button key={shape.name} type="button" title={say(words)} aria-label={say(words)} onClick={() => onChoose(shape.name, words)}>
                  <Drawn shape={shape} />
                </button>
              )
            })}
            {kind === 'Lines'
              ? DRAWN.map(([name, words, path]) => (
                  <button key={name} type="button" title={say(words)} aria-label={say(words)} onClick={() => onChoose(name, words)}>
                    <svg width={22} height={18} viewBox="-1.5 -1.5 23 19" aria-hidden>
                      <path d={path} fill="none" stroke="currentColor" strokeWidth={1.1} />
                    </svg>
                  </button>
                ))
              : null}
          </div>
        </section>
      ))}
    </div>
  )
}

export function SignSheet({ session, onChoose }: { session: SlidesSession; onChoose: (name: string, words: Words) => void }) {
  const say = useWords()
  const signs = useOnce<Sign>(session, 'signs')
  return (
    <div className="shape-sheet signs">
      {grouped(signs).map(([kind, list]) => (
        <section key={kind}>
          <h4>{say(SIGN_KINDS[kind] ?? [kind, kind])}</h4>
          <div>
            {list.map(({ name, label, path }) => {
              const words = signWords(name, label)
              return (
                <button key={name} type="button" title={say(words)} aria-label={say(words)} onClick={() => onChoose(name, words)}>
                  <svg width={22} height={22} viewBox="0 0 24 24" aria-hidden>
                    <path d={path} fill="none" stroke="currentColor" strokeWidth={1.8} strokeLinecap="round" strokeLinejoin="round" />
                  </svg>
                </button>
              )
            })}
          </div>
        </section>
      ))}
    </div>
  )
}
