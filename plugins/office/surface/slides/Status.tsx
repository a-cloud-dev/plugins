import { BookOpen, Grid2x2, LayoutPanelTop, Play, StickyNote } from 'lucide-react'
import { useWords, type Words } from '../core/words.ts'
import type { FrameState, Model } from './model.ts'

const MODES: readonly (readonly [FrameState['mode'], Words, typeof Grid2x2])[] = [
  ['normal', ['Normal', 'Normal'], LayoutPanelTop],
  ['sorter', ['Slide sorter', 'Foliensortierung'], Grid2x2],
  ['reading', ['Reading view', 'Leseansicht'], BookOpen],
]

export function Status({ model }: { model: Model }) {
  const say = useWords()
  const { frame, state, change, run } = model
  const { view, status } = state
  const { drawing } = view
  const act = (words: Words, Icon: typeof Grid2x2, on: boolean, press: () => void) => (
    <button type="button" className="control small wide-only" title={say(words)} aria-label={say(words)} aria-pressed={on} onClick={press}>
      <Icon size={15} aria-hidden />
    </button>
  )
  const hint: Words | null = drawing.painter || drawing.animationPainter ? ['Click the object that should look the same', 'Klicke auf das Objekt, das genauso aussehen soll'] : drawing.tool.kind === 'shape' || drawing.tool.kind === 'textBox' ? ['Drag on the slide to draw', 'Ziehe auf der Folie auf'] : null
  return (
    <>
      <span role="status">{frame.told ? say(frame.told) : hint ? say(hint) : say([`Slide ${view.first + view.slide} of ${view.slides.length}`, `Folie ${view.first + view.slide} von ${view.slides.length}`])}</span>
      {status.hidden ? <span className="wide-only">{say(['Hidden', 'Ausgeblendet'])}</span> : null}
      <span className="views">
        {act(['Notes', 'Notizen'], StickyNote, frame.notes, () => change({ notes: !frame.notes }))}
        {MODES.map(([mode, words, Icon]) => (
          <span key={mode}>{act(words, Icon, frame.mode === mode, () => run({ id: 'ui.mode', params: { mode }, words }))}</span>
        ))}
        {act(['Slide show', 'Bildschirmpräsentation'], Play, false, () => run({ id: 'ui.showHere', words: ['Slide show', 'Bildschirmpräsentation'] }))}
      </span>
    </>
  )
}
