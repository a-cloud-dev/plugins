import { useEffect, useRef, useState } from 'react'
import { useSought } from '../../core/sought.ts'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'
import { Form } from '../../ui/Form.tsx'

type Hit = { slide: number; shape: number | null; cell: readonly [number, number] | null; para: number; start: number; end: number; around?: readonly [string, string, string] }
type Props = { model: Model; replacing: boolean; onReplacing: () => void; onClose: () => void }

const MOST = 200
const AROUND = 18

type Written = { notes?: string; shapes: readonly { id: number; text?: string }[] }

export function snippet(text: string, { para, start, end }: Pick<Hit, 'para' | 'start' | 'end'>): readonly [string, string, string] {
  const line = [...(text.split('\n')[para] ?? '')]
  const from = Math.max(0, start - AROUND)
  return [(from ? '…' : '') + line.slice(from, start).join(''), line.slice(start, end).join(''), line.slice(end, end + 2 * AROUND).join('')]
}
const TICKS: readonly (readonly ['matchCase' | 'wholeWords', Words])[] = [
  ['matchCase', ['Match case', 'Groß-/Kleinschreibung beachten']],
  ['wholeWords', ['Whole words', 'Nur ganze Wörter suchen']],
]

function useHits({ session, state }: Model) {
  const [text, setText] = useState('')
  useSought(setText)
  const [options, setOptions] = useState({ matchCase: false, wholeWords: false })
  const [hits, setHits] = useState<readonly Hit[] | null>(null)
  const [at, setAt] = useState(-1)
  const { revision } = state.view
  useEffect(() => {
    if (!text) return setHits(null)
    const search = async () => {
      const found = (await session.ask<Hit[]>('text.find', { text, ...options })) ?? []
      const slides = [...new Set(found.slice(0, MOST).map(({ slide }) => slide))]
      const told = new Map(await Promise.all(slides.map(async (index) => [index, await session.ask<Written>('slide.inspect', { index })] as const)))
      return found.map((hit) => {
        const written = told.get(hit.slide)
        const whole = hit.shape === null ? written?.notes : hit.cell ? undefined : written?.shapes.find(({ id }) => id === hit.shape)?.text
        return whole === undefined ? hit : { ...hit, around: snippet(whole, hit) }
      })
    }
    const timer = setTimeout(() => void search().then(setHits), 160)
    return () => clearTimeout(timer)
  }, [text, options, session, revision])
  useEffect(() => {
    setAt(-1)
    setHits(null)
  }, [text, options])
  return { text, setText, options, setOptions, hits, at, setAt }
}

export async function showHit({ session, state, change }: Model, { slide, shape, cell, para, start, end }: Hit): Promise<void> {
  if (state.view.slide !== slide) await session.run('slide.go', { index: slide })
  if (shape === null) return change({ notes: true })
  await session.run('text.edit', { id: shape, ...(cell ? { cell } : {}) })
  await session.run('text.select', { anchor: [para, start], caret: [para, end] })
}

export function Find({ model, replacing, onReplacing, onClose }: Props) {
  const say = useWords()
  const { session, readOnly, state, outline } = model
  const field = useRef<HTMLInputElement>(null)
  const { text, setText, options, setOptions, hits, at, setAt } = useHits(model)
  const [waiting, setWaiting] = useState(false)
  const [replacement, setReplacement] = useState('')
  useEffect(() => void field.current?.focus(), [replacing])
  const go = (index: number) => {
    const hit = hits?.[index]
    if (!hit) return
    setAt(index)
    void showHit(model, hit)
  }
  const next = () => {
    if (hits?.length) return go((at + 1) % hits.length)
    if (!hits && text) setWaiting(true)
  }
  useEffect(() => {
    if (!waiting || !hits) return
    setWaiting(false)
    go(0)
  }, [waiting, hits])
  const replace = async (all: boolean) => {
    const hit = hits?.[Math.max(0, at)]
    if (!hit) return
    const done = (await session.run('text.replace', { text, with: replacement, ...options, ...(all ? {} : { at: hit }) })) as { replaced: number } | undefined
    if (done && all) model.tell([`${done.replaced} replaced.`, `${done.replaced} ersetzt.`])
  }
  return (
    <Pane words={replacing ? ['Find and replace', 'Suchen und Ersetzen'] : ['Find', 'Suchen']} onClose={onClose}>
      <Form
        onSend={() => {
          next()
        }}
      >
        <label>
          <span>{say(['Find', 'Suchen nach'])}</span>
          <input ref={field} type="search" value={text} onChange={(event) => setText(event.currentTarget.value)} />
        </label>
        {TICKS.map(([key, words]) => (
          <label key={key} className="check">
            <input type="checkbox" checked={options[key]} onChange={(event) => setOptions({ ...options, [key]: event.currentTarget.checked })} />
            <span>{say(words)}</span>
          </label>
        ))}
        <div className="line">
          <output>{hits ? say([`${hits.length} found`, `${hits.length} gefunden`]) : ''}</output>
          <button type="submit" disabled={!text || hits?.length === 0}>
            {say(['Next', 'Weitersuchen'])}
          </button>
        </div>
      </Form>
      {readOnly ? null : replacing ? (
        <div className="replace">
          <label>
            <span>{say(['Replace with', 'Ersetzen durch'])}</span>
            <input value={replacement} onChange={(event) => setReplacement(event.currentTarget.value)} />
          </label>
          <div className="line">
            <button type="button" disabled={!hits?.length} onClick={() => void replace(false)}>
              {say(['Replace', 'Ersetzen'])}
            </button>
            <button type="button" disabled={!hits?.length} onClick={() => void replace(true)}>
              {say(['Replace all', 'Alle ersetzen'])}
            </button>
          </div>
        </div>
      ) : (
        <button type="button" className="link" onClick={onReplacing}>
          {say(['Replace…', 'Ersetzen …'])}
        </button>
      )}
      {hits?.length ? (
        <ul className="choices">
          {hits.slice(0, MOST).map((hit, index) => (
            <li key={index}>
              <button type="button" className="entry" aria-pressed={at === index} onClick={() => go(index)}>
                <b>{say([`Slide ${state.view.first + hit.slide}`, `Folie ${state.view.first + hit.slide}`])}</b>
                <span>
                  {hit.shape === null ? `${say(['Notes', 'Notizen'])}: ` : ''}
                  {hit.around ? (
                    <>
                      {hit.around[0]}
                      <mark>{hit.around[1]}</mark>
                      {hit.around[2]}
                    </>
                  ) : (
                    outline.titles[hit.slide]
                  )}
                </span>
              </button>
            </li>
          ))}
        </ul>
      ) : null}
    </Pane>
  )
}
