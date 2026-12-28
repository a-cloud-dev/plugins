import { ArrowDown, ArrowUp, MousePointerClick, Play, Star, Timer, Trash2 } from 'lucide-react'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Effect, Model } from '../model.ts'
import { effectWords } from '../names/motions.ts'
import { thingWords } from '../names/things.ts'

const STARTS: Readonly<Record<string, readonly [typeof Star, Words]>> = {
  onClick: [MousePointerClick, ['On click', 'Beim Klicken']],
  withPrevious: [Star, ['With previous', 'Mit vorheriger']],
  afterPrevious: [Timer, ['After previous', 'Nach vorheriger']],
}

function spans(effects: readonly Effect[]): readonly (readonly [from: number, length: number])[] {
  let start = 0
  let end = 0
  return effects.map(({ start: how, delay, duration }) => {
    if (how === 'onClick') [start, end] = [0, 0]
    if (how === 'afterPrevious') start = end
    const from = start + delay
    end = Math.max(end, from + duration)
    return [from, duration] as const
  })
}

export function Animations({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { effects, items, session, readOnly, frame, change } = model
  const bars = spans(effects)
  const most = Math.max(2000, ...bars.map(([from, length]) => from + length))
  const at = effects.find(({ index }) => index === frame.effect)
  const move = (by: number) => {
    if (!at || !effects[at.index + by]) return
    void session.run('animation.move', { index: at.index, to: at.index + by }).then(() => change({ effect: at.index + by }))
  }
  return (
    <Pane words={['Animation pane', 'Animationsbereich']} onClose={onClose}>
      <div className="line tools">
        <button type="button" className="ac-button ac-compact" disabled={!effects.length} onClick={() => model.run({ id: 'ui.preview', words: ['Play', 'Wiedergeben'] })}>
          <Play size={14} aria-hidden /> {say(['Play all', 'Alle wiedergeben'])}
        </button>
        {readOnly ? null : (
          <>
            <button type="button" className="ac-icon-button" disabled={!at} aria-label={say(['Earlier', 'Früher'])} onClick={() => move(-1)}>
              <ArrowUp size={15} aria-hidden />
            </button>
            <button type="button" className="ac-icon-button" disabled={!at} aria-label={say(['Later', 'Später'])} onClick={() => move(1)}>
              <ArrowDown size={15} aria-hidden />
            </button>
            <button type="button" className="ac-icon-button" disabled={!at} aria-label={say(['Remove', 'Entfernen'])} onClick={() => at && void session.run('animation.remove', { index: at.index }).then(() => change({ effect: null }))}>
              <Trash2 size={15} aria-hidden />
            </button>
          </>
        )}
      </div>
      {effects.length ? (
        <ol className="effects">
          {effects.map((effect, order) => {
            const [Icon, words] = STARTS[effect.start] ?? [Star, ['', '']]
            const thing = items.find(({ id }) => id === effect.shape)
            const [from, length] = bars[order] ?? [0, 0]
            return (
              <li key={effect.index}>
                <button
                  type="button"
                  className="entry"
                  aria-pressed={frame.effect === effect.index}
                  onClick={() => {
                    change({ effect: effect.index })
                    void session.run('edit.select', { ids: [effect.shape] })
                  }}
                >
                  <Icon size={13} role="img" aria-label={say(words)} />
                  <b className={`motion ${effect.class}`}>{say(effectWords(effect.effect, effect.effect))}</b>
                  <span>{thing ? say(thingWords(thing)) : ''}</span>
                  <i className={effect.class} style={{ marginLeft: `${(from / most) * 100}%`, width: `${Math.max(2, (length / most) * 100)}%` }} />
                </button>
              </li>
            )
          })}
        </ol>
      ) : (
        <p className="soft">{say(['Select an object and choose an animation.', 'Wähle ein Objekt und dann eine Animation.'])}</p>
      )}
    </Pane>
  )
}
