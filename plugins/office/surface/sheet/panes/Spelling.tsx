import { useEffect, useState } from 'react'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import type { Model } from '../model.ts'

type Placed = Text & { cell: string; times: number }

export function Spelling({ model, onClose }: { model: Model; onClose: () => void }) {
  const { session, state } = model
  const { revision, sheet } = state.view
  const [texts, setTexts] = useState<readonly Placed[] | null>(null)
  useEffect(() => {
    let here = true
    void session.ask<Placed[]>('surface.texts').then((list) => here && setTexts(list ?? []))
    return () => {
      here = false
    }
  }, [session, revision, sheet])
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      {texts ? (
        <Proof
          key={sheet}
          texts={texts}
          about={({ cell, times }) => (times > 1 ? [`Stands in ${times} cells, a change reaches all of them.`, `Steht in ${times} Zellen, eine Änderung gilt für alle.`] : [`Cell ${cell}`, `Zelle ${cell}`])}
          onShow={({ cell }) => void session.run('edit.goTo', { reference: cell })}
          onMend={({ text }, _, to) => void session.run('surface.mend', { text, to })}
        />
      ) : null}
    </Pane>
  )
}
