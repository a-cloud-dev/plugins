import { useEffect, useRef, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import type { Value } from '../../ui/FormDialog.tsx'
import { drawEquation } from '../draw/equation.ts'
import type { Model } from '../model.ts'
import type { SheetSession } from '../session.ts'
import type { Equation } from '../types.ts'
import { send, type Make } from './send.ts'

type Tried = Equation | { error: string; position: number | null }

const READY: readonly (readonly [string, Words])[] = [
  ['x = \\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a}', ['Quadratic formula', 'Quadratische Gleichung']],
  ['a^2 + b^2 = c^2', ['Pythagoras', 'Satz des Pythagoras']],
  ['A = \\pi r^2', ['Area of a circle', 'Kreisfläche']],
  ['(x + a)^n = \\sum_{k=0}^{n} \\binom{n}{k} x^k a^{n-k}', ['Binomial theorem', 'Binomischer Lehrsatz']],
  ['\\bar{x} = \\frac{1}{n} \\sum_{i=1}^{n} x_i', ['Mean value', 'Mittelwert']],
  ['K_n = K_0 \\cdot (1 + p)^n', ['Compound interest', 'Zinseszins']],
]
const WIDTH = 420
const HEIGHT = 96

function Shown({ session, latex }: { session: SheetSession; latex: string }) {
  const say = useWords()
  const canvas = useRef<HTMLCanvasElement>(null)
  const [tried, setTried] = useState<Tried | null>(null)
  useEffect(() => {
    let last = true
    if (!latex.trim()) return setTried(null)
    void session.engine.call<Tried>('equation', latex).then((found) => last && setTried(found))
    return () => void (last = false)
  }, [session, latex])
  useEffect(() => {
    const pen = canvas.current?.getContext('2d')
    if (!pen || (tried && 'error' in tried)) return
    pen.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0)
    pen.clearRect(0, 0, WIDTH, HEIGHT)
    if (!tried) return
    const wide = Math.min(WIDTH, tried.size[0] * 26 + 8)
    pen.translate((WIDTH - wide) / 2, 0)
    drawEquation(pen, tried, wide, HEIGHT, getComputedStyle(pen.canvas).color)
  }, [tried])
  const wrong = tried && 'error' in tried
  return (
    <div className="equation-shown">
      <canvas ref={canvas} width={WIDTH * devicePixelRatio} height={HEIGHT * devicePixelRatio} role="img" aria-label={say(['Preview of the equation', 'Vorschau der Formel'])} />
      <p role="status">{wrong ? say([`Not complete yet${tried.position ? `, look at character ${tried.position}` : ''}`, `Noch nicht vollständig${tried.position ? `, siehe Zeichen ${tried.position}` : ''}`]) : ''}</p>
    </div>
  )
}

function Written({ session, value, onChange }: { session: SheetSession; value: Value; onChange: (value: Value) => void }) {
  const say = useWords()
  const latex = String(value ?? '')
  return (
    <>
      <label>
        <span>{say(['Ready made', 'Vorgefertigt'])}</span>
        <select className="ac-field" value={READY.some(([source]) => source === latex) ? latex : ''} onChange={(event) => onChange(event.currentTarget.value)}>
          <option value="">{say(['Own equation', 'Eigene Formel'])}</option>
          {READY.map(([source, words]) => (
            <option key={source} value={source}>
              {say(words)}
            </option>
          ))}
        </select>
      </label>
      <label>
        <span>{say(['LaTeX, for example \\frac{a}{b}', 'LaTeX, zum Beispiel \\frac{a}{b}'])}</span>
        <textarea className="ac-field" rows={3} spellCheck={false} value={latex} onChange={(event) => onChange(event.currentTarget.value)} />
      </label>
      <Shown session={session} latex={latex} />
    </>
  )
}

const chosen = ({ state }: Model) => state.window?.objects.find(({ kind, id, shape }) => kind === state.chosen?.kind && id === state.chosen.id && shape === 'Equation')

const equation: Make = (model, params) => {
  const held = params?.fresh ? undefined : chosen(model)
  return {
    words: held ? ['Edit equation', 'Formel bearbeiten'] : ['Equation', 'Formel'],
    submit: held ? ['OK', 'OK'] : ['Insert', 'Einfügen'],
    start: { latex: held?.title ?? '' },
    fields: [{ key: 'latex', words: ['Equation', 'Formel'], type: 'own', draw: (value, onChange) => <Written session={model.session} value={value} onChange={onChange} /> }],
    done: async ({ latex }) => (!String(latex).trim() ? '' : held ? send(model, 'equation.edit', { id: held.id, latex }) : send(model, 'insert.equation', { latex })),
  }
}

export const equationDialogs: Readonly<Record<string, Make>> = { equation }
