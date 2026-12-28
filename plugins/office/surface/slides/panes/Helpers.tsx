import { useEffect, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import { LookSheet } from '../Gallery.tsx'
import type { Model } from '../model.ts'
import { slideWords } from '../dialogs/send.ts'

const IDEAS: Readonly<Record<string, Words>> = {
  fullBleed: ['Full picture, title on a band', 'Vollbild mit Titel auf einem Band'],
  pictureLeft: ['Picture on the left', 'Bild links'],
  pictureRight: ['Picture on the right', 'Bild rechts'],
  framed: ['Framed picture', 'Gerahmtes Bild'],
  titleColumn: ['Title beside the text', 'Titel neben dem Text'],
  centred: ['Centred title', 'Zentrierter Titel'],
  titleBottom: ['Title at the foot', 'Titel unten'],
}

export function Ideas({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state } = model
  const { revision, slide, slides } = state.view
  const [ideas, setIdeas] = useState<readonly { id: string; label: string }[] | null>(null)
  useEffect(() => void session.ask<{ id: string; label: string }[]>('design.ideas').then((list) => setIdeas(list ?? [])), [session, slides[slide]?.stamp, slide])
  return (
    <Pane words={['Design ideas', 'Designideen']} onClose={onClose}>
      {ideas?.length ? <LookSheet key={revision} model={model} width={236} columns={1} choices={ideas.map(({ id, label }) => ({ key: id, id: 'design.applyIdea', params: { id }, words: IDEAS[id] ?? [label, label], named: true }))} /> : <p className="soft">{say(['Add a title, a text or a picture to get ideas.', 'Füge Titel, Text oder Bild hinzu, um Ideen zu bekommen.'])}</p>}
    </Pane>
  )
}

const ISSUES: readonly (readonly [RegExp, Words, Words])[] = [
  [/slide title/i, ['Slide without a title', 'Folie ohne Titel'], ['Give the slide a title so that it can be found.', 'Gib der Folie einen Titel, damit man sie findet.']],
  [/link text/i, ['Link text says too little', 'Linktext sagt zu wenig'], ['Say in the text where the link leads.', 'Sag im Text, wohin der Link führt.']],
  [/file name/i, ['Alt text is a file name', 'Alternativtext ist ein Dateiname'], ['Describe what the picture shows.', 'Beschreibe, was das Bild zeigt.']],
  [/alternative text/i, ['No alt text', 'Kein Alternativtext'], ['Describe the object or mark it as decoration.', 'Beschreibe das Objekt oder markiere es als Dekoration.']],
  [/header row/i, ['Table without a header row', 'Tabelle ohne Überschriftenzeile'], ['Switch on the header row in table design.', 'Schalte die Überschrift im Tabellenentwurf ein.']],
  [/reading order/i, ['Check the reading order', 'Lesereihenfolge prüfen'], ['Order the objects in the selection pane.', 'Ordne die Objekte im Auswahlbereich.']],
  [/contrast/i, ['Hard to read contrast', 'Schwer lesbarer Kontrast'], ['Choose a darker or lighter text colour.', 'Wähle eine dunklere oder hellere Schriftfarbe.']],
]

export function Accessible({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state } = model
  const [issues, setIssues] = useState<readonly { slide: number; shape: number | null; issue: string }[] | null>(null)
  useEffect(() => {
    const timer = setTimeout(() => void session.ask<{ slide: number; shape: number | null; issue: string }[]>('review.accessibility').then((list) => setIssues(list ?? [])), 200)
    return () => clearTimeout(timer)
  }, [session, state.view.revision])
  const go = async (slide: number, shape: number | null) => {
    await session.run('slide.go', { index: slide })
    if (shape !== null) await session.run('edit.select', { ids: [shape] })
  }
  return (
    <Pane words={['Accessibility', 'Barrierefreiheit']} onClose={onClose}>
      {issues?.length === 0 ? <p className="soft">{say(['Nothing found. People with a screen reader can follow these slides.', 'Nichts gefunden. Menschen mit Screenreader können diesen Folien folgen.'])}</p> : null}
      <ul className="choices advice">
        {issues?.map(({ slide, shape, issue }, at) => {
          const [, words, advice] = ISSUES.find(([pattern]) => pattern.test(issue)) ?? [null, [issue, issue] as const, ['', ''] as const]
          return (
            <li key={at}>
              <button type="button" className="entry" onClick={() => void go(slide, shape)}>
                <b>{say(words)}</b>
                <span>{slideWords(model, slide)}</span>
                <small>{say(advice)}</small>
              </button>
            </li>
          )
        })}
      </ul>
    </Pane>
  )
}

type Foreign = { name: string; slides: readonly { index: number; title: string; hidden: boolean }[] }

export function Reuse({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, frame } = model
  const [found, setFound] = useState<Foreign | null>(null)
  const [keep, setKeep] = useState(false)
  const file = frame.reuse
  useEffect(() => {
    setFound(null)
    if (file) void session.run('slide.reuseList', { ...file }).then((list) => setFound((list as Foreign | undefined) ?? null))
  }, [session, file])
  const take = (slides?: readonly number[]) => file && void session.run('slide.reuse', { ...file, keepFormatting: keep, ...(slides ? { slides } : {}) })
  return (
    <Pane words={['Reuse slides', 'Folien wiederverwenden']} onClose={onClose}>
      <button type="button" className="ac-button" onClick={() => model.run({ id: 'ui.reuse', params: { choose: true }, words: ['Choose a file', 'Datei auswählen'] })}>
        {say(['Choose a presentation…', 'Präsentation auswählen …'])}
      </button>
      {found ? (
        <>
          <label className="check">
            <input type="checkbox" className="ac-checkbox" checked={keep} onChange={(event) => setKeep(event.currentTarget.checked)} />
            <span>{say(['Keep source formatting', 'Ursprüngliche Formatierung beibehalten'])}</span>
          </label>
          <button type="button" className="ac-button" onClick={() => take()}>
            {say(['Insert all slides', 'Alle Folien einfügen'])}
          </button>
          <ul className="choices">
            {found.slides.map(({ index, title }) => (
              <li key={index}>
                <button type="button" className="entry" onClick={() => take([index])}>
                  <b>{index + 1}</b>
                  <span>{title || say(['No title', 'Ohne Titel'])}</span>
                </button>
              </li>
            ))}
          </ul>
        </>
      ) : (
        <p className="soft">{say(['Take single slides out of another presentation.', 'Übernimm einzelne Folien aus einer anderen Präsentation.'])}</p>
      )}
    </Pane>
  )
}

export function DiagramText({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const { session, state, readOnly } = model
  const shape = state.status.shape
  const nodes = shape?.data.diagram?.nodes
  const held = (nodes ?? []).map(({ text, level }) => '\t'.repeat(level) + text).join('\n')
  const [text, setText] = useState(held)
  useEffect(() => setText(held), [shape?.data.id, held])
  const send = () => text !== held && void session.run('smartArt.setNodes', { nodes: text.split('\n').map((line) => ({ text: line.trim(), level: /^\t*/.exec(line)?.[0].length ?? 0 })) })
  return (
    <Pane words={['Diagram text', 'Text der Diagrammgrafik']} onClose={onClose}>
      {nodes ? (
        <>
          <textarea
            className="ac-field points"
            rows={12}
            value={text}
            readOnly={readOnly}
            aria-label={say(['Points', 'Punkte'])}
            onChange={(event) => setText(event.currentTarget.value)}
            onBlur={send}
            onSelect={(event) => model.change({ point: event.currentTarget.value.slice(0, event.currentTarget.selectionStart).split('\n').length - 1 })}
            onKeyDown={(event) => {
              if (event.key !== 'Tab') return
              event.preventDefault()
              const { selectionStart: at, value } = event.currentTarget
              const line = value.lastIndexOf('\n', at - 1) + 1
              setText(event.shiftKey ? value.slice(0, line) + value.slice(line).replace(/^\t/, '') : `${value.slice(0, line)}\t${value.slice(line)}`)
            }}
          />
          <p className="soft">{say(['One line per shape. Tab moves a point down a level.', 'Eine Zeile je Form. Tabulator stuft einen Punkt tiefer.'])}</p>
          <button type="button" className="ac-button ac-filled" disabled={readOnly || text === held} onClick={send}>
            {say(['Apply', 'Übernehmen'])}
          </button>
        </>
      ) : (
        <p className="soft">{say(['Select a diagram.', 'Wähle eine Diagrammgrafik.'])}</p>
      )}
    </Pane>
  )
}
