import { useEffect, useState } from 'react'
import { useWords } from '../core/words.ts'
import type { Model } from './model.ts'

type Entry = { id: number; placeholder?: string; text?: string }
type Told = { shapes: readonly Entry[] }

const TITLES = new Set(['title', 'ctrTitle'])
const BODIES = new Set(['body', 'obj', 'subTitle'])

function Lines({ model, slide, stamp }: { model: Model; slide: number; stamp: number }) {
  const say = useWords()
  const { session, readOnly } = model
  const [entries, setEntries] = useState<readonly Entry[]>([])
  useEffect(() => {
    void session.ask<Told>('slide.inspect', { index: slide }).then((told) => setEntries((told?.shapes ?? []).filter(({ placeholder = '' }) => TITLES.has(placeholder) || BODIES.has(placeholder)).toSorted((one, two) => Number(TITLES.has(two.placeholder ?? '')) - Number(TITLES.has(one.placeholder ?? '')))))
  }, [session, slide, stamp])
  const keep = async (id: number, held: string, text: string) => {
    if (text === held) return
    if (session.store.get().view.slide !== slide) await session.run('slide.go', { index: slide })
    await session.run('text.set', { id, text })
  }
  return entries.map(({ id, placeholder = '', text = '' }) => (
    <textarea
      key={`${id}:${text}`}
      className={TITLES.has(placeholder) ? 'title' : undefined}
      defaultValue={text}
      rows={Math.max(1, text.split('\n').length)}
      readOnly={readOnly}
      placeholder={TITLES.has(placeholder) ? say(['Title', 'Titel']) : say(['Text', 'Text'])}
      aria-label={say([`Slide ${slide + 1}: ${TITLES.has(placeholder) ? 'title' : 'text'}`, `Folie ${slide + 1}: ${TITLES.has(placeholder) ? 'Titel' : 'Text'}`])}
      onKeyDown={(event) => event.stopPropagation()}
      onFocus={() => session.store.get().view.slide === slide || void session.run('slide.go', { index: slide })}
      onBlur={(event) => void keep(id, text, event.currentTarget.value)}
    />
  ))
}

export function OutlineList({ model }: { model: Model }) {
  const say = useWords()
  const { view } = model.state
  return (
    <ol className="slides outline" aria-label={say(['Outline', 'Gliederung'])}>
      {view.slides.map(({ id, stamp }, index) => (
        <li key={id} aria-current={view.slide === index}>
          <b>{view.first + index}</b>
          <div>
            <Lines model={model} slide={index} stamp={stamp} />
          </div>
        </li>
      ))}
    </ol>
  )
}
