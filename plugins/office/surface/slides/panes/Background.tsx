import { useState } from 'react'
import type { Params } from '../../core/session.ts'
import { useWords, type Words } from '../../core/words.ts'
import { base64, choosePictures } from '../../ui/files.ts'
import { Pane } from '../../ui/Pane.tsx'
import { Tick } from '../../ui/Tick.tsx'
import { DeckSwatch } from '../colours.tsx'
import type { Model } from '../model.ts'
import { Label, Picked, Section } from '../../ui/Fold.tsx'

const WAYS: readonly (readonly [string, Words])[] = [
  ['90', ['Downwards', 'Nach unten']],
  ['0', ['To the right', 'Nach rechts']],
  ['45', ['Diagonal', 'Diagonal']],
  ['radial', ['From the centre', 'Von der Mitte']],
]
const SOFT: readonly unknown[] = [{ scheme: 'accent1', lumMod: 20, lumOff: 80 }, 'bg1']

export function Background({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { state, readOnly } = model
  const { background, graphics } = state.status
  const [last, setLast] = useState<Params | null>(null)
  const [ends, setEnds] = useState(SOFT)
  const [way, setWay] = useState('90')
  const send = (params: Params) => {
    if (readOnly) return
    setLast(params)
    model.run({ id: 'design.background', params, words: ['Background', 'Hintergrund'] })
  }
  const gradient = (colours: readonly unknown[], turn: string) => send({ gradient: { stops: colours.map((colour, at) => [at, colour]), ...(turn === 'radial' ? { kind: 'radial' } : { kind: 'linear', angle: Number(turn) }) } })
  const picture = () => choosePictures(([file]) => file && void base64(file).then((data) => send({ picture: data })))
  return (
    <Pane words={['Format background', 'Hintergrund formatieren']} onClose={onClose}>
      <div className="folds">
        <Section words={['Colour', 'Farbe']}>
          <div className="line">
            <Label words={['Solid', 'Einfarbig']} />
            <DeckSwatch model={model} words={['Background colour', 'Hintergrundfarbe']} shown={null} onChoose={(color) => color !== null && send({ color })} />
          </div>
        </Section>
        <Section words={['Gradient', 'Farbverlauf']}>
          <Picked words={['Direction', 'Richtung']} value={way} options={WAYS} onChoose={(turn) => (setWay(turn), gradient(ends, turn))} />
          {([0, 1] as const).map((at) => (
            <div key={at} className="line">
              <Label words={at ? ['To', 'Bis'] : ['From', 'Von']} />
              <DeckSwatch
                model={model}
                words={at ? ['To', 'Bis'] : ['From', 'Von']}
                shown={null}
                onChoose={(colour) => {
                  const next = ends.map((held, place) => (place === at ? colour : held))
                  setEnds(next)
                  gradient(next, way)
                }}
              />
            </div>
          ))}
        </Section>
        <Section words={['Picture', 'Bild']}>
          <button type="button" className="ac-button" disabled={readOnly} onClick={picture}>
            {say(['Choose a picture…', 'Bild auswählen …'])}
          </button>
        </Section>
        <Section words={['Options', 'Optionen']}>
          <Tick words={['Hide background graphics', 'Hintergrundgrafiken ausblenden']} on={!graphics} onChange={(hide) => model.run({ id: 'design.hideBackgroundGraphics', params: { hide }, words: ['Background', 'Hintergrund'] })} />
          <div className="line">
            <button type="button" className="ac-button" disabled={readOnly || !last} onClick={() => last && send({ ...last, all: true })}>
              {say(['Apply to all', 'Für alle'])}
            </button>
            <button type="button" className="ac-button" disabled={readOnly || !background} onClick={() => send({ reset: true })}>
              {say(['Reset', 'Zurücksetzen'])}
            </button>
          </div>
        </Section>
      </div>
    </Pane>
  )
}
