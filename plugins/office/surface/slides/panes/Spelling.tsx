import { useEffect, useState } from 'react'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import type { Model } from '../model.ts'

type Placed = Text & { slide: number; shape: number; row?: number; col?: number; para: number }

export function Spelling({ model, onClose }: { model: Model; onClose: () => void }) {
  const { session, state } = model
  const [texts, setTexts] = useState<readonly Placed[] | null>(null)
  useEffect(() => void session.ask<Placed[]>('office.texts').then((list) => setTexts(list ?? [])), [session, state.view.revision])
  const show = async ({ slide, shape }: Placed) => {
    if (session.store.get().view.slide !== slide) await session.run('slide.go', { index: slide })
    await session.run('edit.select', { ids: [shape] })
  }
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      {texts ? <Proof texts={texts} onShow={(text) => void show(text)} onMend={({ slide: _, text: __, lang: ___, ...place }, change) => void session.run('review.spellingChange', { ...place, start: change.start, word: change.old, to: change.new })} /> : null}
    </Pane>
  )
}
