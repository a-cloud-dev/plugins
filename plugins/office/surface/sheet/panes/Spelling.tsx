import { useEffect, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Checked, type Wrong } from '../../ui/Checked.tsx'
import { LANGUAGES } from '../../ui/languages.ts'
import { Pane } from '../../ui/Pane.tsx'
import { Proof, type Text } from '../../ui/Proof.tsx'
import type { Model } from '../model.ts'

type Placed = Text & { cell: string; times: number; note?: boolean; shape?: number; edge?: string }

function placed({ cell, times, note, shape, edge }: Placed): Words {
  if (edge) return edge.toLowerCase().endsWith('header') ? ['Header', 'Kopfzeile'] : ['Footer', 'Fußzeile']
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
  const say = useWords()
  const [language, setLanguage] = useState(() => session.spoken ?? (document.documentElement.lang.startsWith('de') ? 'de-DE' : 'en-US'))
  const [texts, setTexts] = useState<readonly Placed[] | null>(null)
  useEffect(() => {
    let here = true
    void session.ask<Placed[]>('surface.texts').then((list) => here && setTexts(list ?? []))
    return () => {
      here = false
    }
  }, [session, revision, sheet, language])
  const show = async ({ cell, shape }: Pick<Placed, 'cell' | 'shape'>) => {
    if (!cell) return
    await session.run('edit.goTo', { reference: cell })
    session.choose(shape ? { kind: 'shape', id: shape } : null)
  }
  const speak = async (lang: string) => {
    await session.speaks(lang)
    setLanguage(lang)
  }
  return (
    <Pane words={['Spelling', 'Rechtschreibung']} onClose={onClose}>
      <label>
        <span>{say(['Language', 'Sprache'])}</span>
        <select className="ac-field" value={language} onChange={(event) => void speak(event.currentTarget.value)}>
          {LANGUAGES.map(([lang, words]) => (
            <option key={lang} value={lang}>
              {say(words)}
            </option>
          ))}
        </select>
      </label>
      <Checked<Placed & Wrong>
        key={`${sheet} ${language}`}
        session={session}
        turn={revision}
        run={model.run}
        about={placed}
        onShow={(slip) => void show(slip)}
        onTake={({ text, cell, note, shape, edge, start, word }, to) => session.run('surface.mend', { text, to: put(text, start, word, to), cell, note, shape, edge })}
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
