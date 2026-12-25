import { useEffect, useState } from 'react'
import type { Words } from '../../core/words.ts'
import { Checked, type Wrong } from '../../ui/Checked.tsx'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import type { Model } from '../model.ts'

type Placed = Text & { cell: string; times: number; note?: boolean; shape?: number }

function placed({ cell, times, note, shape }: Placed): Words {
  if (shape) return ['Text in a shape', 'Text in einer Form']
  if (note) return [`Note at ${cell}`, `Notiz an ${cell}`]
  return times > 1 ? [`Stands in ${times} cells, a change reaches all of them.`, `Steht in ${times} Zellen, eine Änderung gilt für alle.`] : [`Cell ${cell}`, `Zelle ${cell}`]
}

function put(text: string, start: number, word: string, to: string): string {
  const signs = [...text]
  return [...signs.slice(0, start), to, ...signs.slice(start + [...word].length)].join('')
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
  const show = async ({ cell, shape }: Pick<Placed, 'cell' | 'shape'>) => {
    await session.run('edit.goTo', { reference: cell })
    session.choose(shape ? { kind: 'shape', id: shape } : null)
  }
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      <Checked<Placed & Wrong>
        key={sheet}
        session={session}
        turn={revision}
        run={model.run}
        about={placed}
        onShow={(slip) => void show(slip)}
        onTake={({ text, cell, note, shape, start, word }, to) => session.run('surface.mend', { text, to: put(text, start, word, to), cell, note, shape })}
      >
      {texts?.length ? (
        <Proof
          key={sheet}
          texts={texts}
          about={placed}
          onShow={(text) => void show(text)}
          onMend={({ text, cell, note, shape }, _, to) => void session.run('surface.mend', { text, to, cell, note, shape })}
        />
      ) : null}
      </Checked>
    </Pane>
  )
}
