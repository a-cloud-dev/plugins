import { useEffect, useState } from 'react'
import { reachable, type Mended } from '../../core/mending.ts'
import { Checked, type Wrong } from '../../ui/Checked.tsx'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import type { Model } from '../model.ts'

type Place = { slide: number; shape: number | null; row?: number; col?: number; para: number }
type Placed = Text & Place

export function Spelling({ model, onClose }: { model: Model; onClose: () => void }) {
  const { session, state, change: arrange } = model
  const [texts, setTexts] = useState<readonly Placed[] | null>(null)
  useEffect(() => void session.ask<Placed[]>('office.texts').then((list) => setTexts(list ?? [])), [session, state.view.revision])
  const show = async ({ slide, shape }: Place) => {
    if (session.store.get().view.slide !== slide) await session.run('slide.go', { index: slide })
    if (shape === null) return arrange({ notes: true })
    await session.run('edit.select', { ids: [shape] })
  }
  const mend = ({ slide, shape, row, col, para, text }: Placed, change: Mended) => {
    if (shape !== null) return session.run('review.spellingChange', { shape, row, col, para, start: change.start, word: change.old, to: change.new })
    const { start, old, new: to } = reachable(text, change)
    return session.run('text.replace', { text: old, with: to, matchCase: true, at: { slide, shape, para, start } })
  }
  const take = ({ slide, shape, row, col, para, start, word }: Place & Wrong, to: string) =>
    shape === null ? session.run('text.replace', { text: word, with: to, matchCase: true, at: { slide, shape, para, start } }) : session.run('review.spellingChange', { shape, row, col, para, start, word, to })
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      <Checked<Place & Wrong> session={session} turn={state.view.revision} run={model.run} onShow={(slip) => void show(slip)} onTake={take}>
        {texts?.length ? <Proof texts={texts} onShow={(text) => void show(text)} onMend={(text, mending) => void mend(text, mending)} /> : null}
      </Checked>
    </Pane>
  )
}
