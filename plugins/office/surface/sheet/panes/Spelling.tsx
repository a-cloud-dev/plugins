import { useEffect, useState } from 'react'
import type { Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import type { Model } from '../model.ts'

type Placed = Text & { cell: string; times: number; note?: boolean; shape?: number }

function placed({ cell, times, note, shape }: Placed): Words {
  if (shape) return ['Text in a shape', 'Text in einer Form']
  if (note) return [`Note at ${cell}`, `Notiz an ${cell}`]
  return times > 1 ? [`Stands in ${times} cells, a change reaches all of them.`, `Steht in ${times} Zellen, eine Änderung gilt für alle.`] : [`Cell ${cell}`, `Zelle ${cell}`]
}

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
  const show = async ({ cell, shape }: Placed) => {
    await session.run('edit.goTo', { reference: cell })
    session.choose(shape ? { kind: 'shape', id: shape } : null)
  }
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      {texts ? (
        <Proof
          key={sheet}
          texts={texts}
          about={placed}
          onShow={(text) => void show(text)}
          onMend={({ text, cell, note, shape }, _, to) => void session.run('surface.mend', { text, to, cell, note, shape })}
        />
      ) : null}
    </Pane>
  )
}
