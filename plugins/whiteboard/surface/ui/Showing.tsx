import { useEffect, useState } from 'react'
import { useWords } from '../core/words.ts'
import { fitted } from '../draw/view.ts'
import { reading } from '../model/arrange.ts'
import type { Session } from '../tools/session.ts'
import { SignButton } from './Button.tsx'

const EDGE = 24
const KEYS: Readonly<Record<string, number>> = { ArrowRight: 1, ArrowDown: 1, PageDown: 1, ' ': 1, ArrowLeft: -1, ArrowUp: -1, PageUp: -1 }

export function Showing({ session, onClose }: { session: Session; onClose: () => void }) {
  const say = useWords()
  const { board, stage } = session
  const [at, setAt] = useState(0)
  const frames = reading(board.all().filter(({ kind }) => kind === 'frame'))
  const nth = Math.min(at, frames.length - 1)
  const frame = frames[nth]
  const go = (by: number): void => setAt(Math.max(0, Math.min(frames.length - 1, nth + by)))
  useEffect(() => {
    if (!frame) return onClose()
    const fit = (): void => stage.look(fitted(frame, stage.w, stage.h, EDGE, 8))
    fit()
    addEventListener('resize', fit)
    return () => removeEventListener('resize', fit)
  }, [frame?.id])
  useEffect(() => {
    session.editor.choose([])
    session.editor.use('hand')
    return () => session.editor.use('select')
  }, [session])
  useEffect(() => {
    const key = (event: KeyboardEvent): void => {
      const by = KEYS[event.key]
      if (event.key === 'Tab' || ((event.key === ' ' || event.key === 'Enter') && event.target instanceof HTMLButtonElement)) return
      event.preventDefault()
      event.stopPropagation()
      if (event.key === 'Escape') onClose()
      else if (by !== undefined) go(by)
    }
    addEventListener('keydown', key, true)
    return () => removeEventListener('keydown', key, true)
  })
  return (
    <div className="tray showing" role="group" aria-label={say(['Showing frame by frame', 'Rahmen für Rahmen zeigen'])}>
      <SignButton words={['Previous frame', 'Vorheriger Rahmen']} sign="arrow-left" disabled={nth <= 0} onPress={() => go(-1)} />
      <span role="status">
        {nth + 1}/{frames.length} {frame?.text}
      </span>
      <SignButton words={['Next frame', 'Nächster Rahmen']} sign="arrow-right" disabled={nth >= frames.length - 1} onPress={() => go(1)} />
      <SignButton words={['Stop showing', 'Zeigen beenden']} sign="close" onPress={onClose} />
    </div>
  )
}
