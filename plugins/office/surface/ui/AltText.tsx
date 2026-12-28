import { useWords } from '../core/words.ts'
import { Pane } from './Pane.tsx'
import { Tick } from './Tick.tsx'
import { Typed } from './Typed.tsx'

export type Described = { key: string | number; text: string; decorative: boolean }

type Props = { held: Described | null; readOnly: boolean; onChange: (said: { text: string } | { decorative: boolean }) => Promise<unknown>; onClose: () => void }

export function AltText({ held, readOnly, onChange, onClose }: Props) {
  const say = useWords()
  return (
    <Pane words={['Alt text', 'Alternativtext']} onClose={onClose}>
      {held ? (
        <div className="described" key={held.key}>
          <p className="soft">{say(['Describe in one or two sentences what can be seen, for people who cannot see it.', 'Beschreib in ein bis zwei Sätzen, was zu sehen ist, für Menschen, die es nicht sehen.'])}</p>
          <Typed long words={['Description', 'Beschreibung']} value={held.text} readOnly={readOnly || held.decorative} onChoose={(text) => onChange({ text })} />
          <Tick words={['Only decoration', 'Nur Dekoration']} on={held.decorative} onChange={(decorative) => readOnly || void onChange({ decorative })} />
        </div>
      ) : (
        <p className="soft">{say(['Select a picture or another object to describe it.', 'Wähle ein Bild oder ein anderes Objekt, um es zu beschreiben.'])}</p>
      )}
    </Pane>
  )
}
