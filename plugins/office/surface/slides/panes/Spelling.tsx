import { useEffect, useState } from 'react'
import { reachable, type Mended } from '../../core/mending.ts'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import type { Model } from '../model.ts'

type Placed = Text & { slide: number; shape: number | null; row?: number; col?: number; para: number }

export function Spelling({ model, onClose }: { model: Model; onClose: () => void }) {
  const { session, state, change: arrange } = model
  const [texts, setTexts] = useState<readonly Placed[] | null>(null)
  useEffect(() => void session.ask<Placed[]>('office.texts').then((list) => setTexts(list ?? [])), [session, state.view.revision])
  const show = async ({ slide, shape }: Placed) => {
    if (session.store.get().view.slide !== slide) await session.run('slide.go', { index: slide })
    if (shape === null) return arrange({ notes: true })
    await session.run('edit.select', { ids: [shape] })
  }
  const mend = ({ slide, shape, row, col, para, text }: Placed, change: Mended) => {
    if (shape !== null) return session.run('review.spellingChange', { shape, row, col, para, start: change.start, word: change.old, to: change.new })
    const { start, old, new: to } = reachable(text, change)
    return session.run('text.replace', { text: old, with: to, matchCase: true, at: { slide, shape, para, start } })
  }
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      {texts ? <Proof texts={texts} onShow={(text) => void show(text)} onMend={(text, mending) => void mend(text, mending)} /> : null}
    </Pane>
  )
}
