import { unifiedMergeView } from '@codemirror/merge'
import { EditorState } from '@codemirror/state'
import { EditorView } from '@codemirror/view'
import { useEffect, useRef } from 'react'
import { useWords } from '../core/words.ts'
import { reading } from '../editor/setup.ts'
import type { Looked } from './History.tsx'
import { useAround } from './around.ts'

export function Compared({ looked }: { looked: Looked }) {
  const { work } = useAround()
  const say = useWords()
  const place = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!place.current) return
    const view = new EditorView({
      parent: place.current,
      state: EditorState.create({
        doc: looked.after ?? '',
        extensions: [reading(work.surface.theme.locale), unifiedMergeView({ original: looked.before, mergeControls: false, collapseUnchanged: { margin: 3, minSize: 6 } })],
      }),
    })
    return () => view.destroy()
  }, [looked, work])
  return (
    <section className="editor compared" aria-label={say(['What changed', 'Was sich geändert hat'])}>
      <header className="strip">
        <h2>{looked.path}</h2>
        <small className="count">{say(['Red was before, green came after', 'Rot war davor, Grün kam danach'])}</small>
      </header>
      <div ref={place} className="code" />
    </section>
  )
}
