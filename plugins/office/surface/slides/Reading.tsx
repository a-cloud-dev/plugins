import { useEffect, useMemo } from 'react'
import { useWords } from '../core/words.ts'
import type { Model } from './model.ts'
import { Thumb } from './Thumb.tsx'
import { Thumbs } from './thumbs.ts'

export function Reading({ model, width }: { model: Model; width: number }) {
  const say = useWords()
  const { session, state, outline } = model
  const { view } = state
  const thumbs = useMemo(() => new Thumbs(session), [session])
  useEffect(() => void document.querySelector(`.reading [data-slide="${view.slide}"]`)?.scrollIntoView({ block: 'start' }), [])
  return (
    <div className="reading" role="list" tabIndex={0} aria-label={say(['Slides', 'Folien'])}>
      {view.slides.map(({ id, stamp, hidden }, index) =>
        hidden ? null : (
          <figure key={id} role="listitem" data-slide={index} aria-label={`${view.first + index} ${outline.titles[index] ?? ''}`} onDoubleClick={() => void session.run('slide.go', { index }).then(() => model.change({ mode: 'normal' }))}>
            <Thumb thumbs={thumbs} wanted={{ method: 'small', args: [index], stamp: String(stamp) }} width={width} size={view.size} />
          </figure>
        ),
      )}
    </div>
  )
}
