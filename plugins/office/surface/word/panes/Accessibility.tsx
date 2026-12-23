import { useCallback, useEffect, useState } from 'react'
import { useStore } from '../../core/store.ts'
import { useWords, type Words } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'

type Issue = { kind: 'error' | 'warning' | 'tip'; rule: string; pos?: unknown; select?: { anchor: unknown; focus: unknown }; action?: { command: string; params?: Record<string, unknown> } }

const RULES: Readonly<Record<string, readonly [Words, Words]>> = {
  altText: [['Picture without a description', 'Bild ohne Beschreibung'], ['Say in a sentence what can be seen.', 'Sag in einem Satz, was zu sehen ist.']],
  tableAltText: [['Table without a description', 'Tabelle ohne Beschreibung'], ['A short text helps whoever does not see the table.', 'Ein kurzer Text hilft allen, die die Tabelle nicht sehen.']],
  tableHeader: [['Table without a header row', 'Tabelle ohne Überschriftenzeile'], ['A screen reader then knows what each column is about.', 'Ein Screenreader weiß dann, worum es in jeder Spalte geht.']],
  mergedCells: [['Table with merged cells', 'Tabelle mit verbundenen Zellen'], ['Simple rows and columns are easier to follow.', 'Einfache Zeilen und Spalten sind leichter zu verfolgen.']],
  blankRow: [['Empty row in a table', 'Leere Zeile in einer Tabelle'], ['Use the row height for more room.', 'Nimm für mehr Abstand die Zeilenhöhe.']],
  blankColumn: [['Empty column in a table', 'Leere Spalte in einer Tabelle'], ['Use the column width for more room.', 'Nimm für mehr Abstand die Spaltenbreite.']],
  blankParagraphs: [['Space made with empty lines', 'Abstand aus Leerzeilen'], ['Use the space before or after a paragraph.', 'Nimm den Abstand vor oder nach dem Absatz.']],
  headingOrder: [['A heading level is skipped', 'Eine Überschriftenebene fehlt'], ['Heading 2 should follow heading 1, and so on.', 'Auf Überschrift 1 folgt Überschrift 2 und so weiter.']],
  contrast: [['Text is hard to read', 'Text ist schwer lesbar'], ['Choose a darker text or a lighter background.', 'Wähle eine dunklere Schrift oder einen helleren Hintergrund.']],
  linkText: [['Link text says too little', 'Linktext sagt zu wenig'], ['Say in the text where the link leads.', 'Sag im Text, wohin der Link führt.']],
  floating: [['Object floats beside the text', 'Objekt steht frei neben dem Text'], ['In line with the text it is read at the right place.', 'Mit Text in Zeile wird es an der richtigen Stelle vorgelesen.']],
  docTitle: [['The document has no title', 'Das Dokument hat keinen Titel'], ['Enter it under File, Info.', 'Trag ihn unter Datei, Informationen ein.']],
  documentLanguage: [['The document has no language', 'Das Dokument hat keine Sprache'], ['Choose it under Review, Language.', 'Wähle sie unter Überprüfen, Sprache.']],
}
const OTHER: readonly [Words, Words] = [['Hard to use with a screen reader', 'Schwer mit einem Screenreader zu lesen'], ['Please have a look at this place.', 'Bitte sieh dir diese Stelle an.']]
const FIXES: Readonly<Record<string, Words>> = {
  altText: ['Only decoration', 'Nur Verzierung'],
  floating: ['In line with text', 'Mit Text in Zeile'],
  tableHeader: ['Use the first row', 'Erste Zeile nehmen'],
}
const KINDS: readonly (readonly [Issue['kind'], Words])[] = [
  ['error', ['Mistakes', 'Fehler']],
  ['warning', ['Warnings', 'Warnungen']],
  ['tip', ['Tips', 'Tipps']],
]

export function Accessibility({ model, readOnly, onClose }: { model: Model; readOnly: boolean; onClose: () => void }) {
  const say = useWords()
  const { session } = model
  const revision = useStore(session.store, (state) => state.view.revision)
  const [issues, setIssues] = useState<readonly Issue[] | null>(null)
  useEffect(() => {
    const wait = setTimeout(() => void session.ask<{ issues: Issue[] } | Issue[]>('file.accessibility').then((found) => setIssues(Array.isArray(found) ? found : (found?.issues ?? []))), 200)
    return () => clearTimeout(wait)
  }, [session, revision])
  const go = useCallback(({ pos, select }: Issue) => (select ? session.run('select.range', select) : pos ? session.run('caret.set', { pos }) : Promise.resolve()), [session])
  const fix = async (issue: Issue) => {
    await go(issue)
    if (issue.action) await session.run(issue.action.command, issue.action.params)
  }
  return (
    <Pane words={['Accessibility', 'Barrierefreiheit']} onClose={onClose}>
      {issues?.length === 0 ? <p>{say(['No barriers found.', 'Keine Barrieren gefunden.'])}</p> : null}
      {KINDS.map(([kind, title]) => {
        const list = (issues ?? []).filter((issue) => issue.kind === kind)
        if (list.length === 0) return null
        return (
          <section key={kind}>
            <h3>
              {say(title)} ({list.length})
            </h3>
            <ul className="choices advice">
              {list.map((issue, at) => {
                const [words, advice] = RULES[issue.rule] ?? OTHER
                const repair = !readOnly && issue.action ? FIXES[issue.rule] : undefined
                return (
                  <li key={at}>
                    <button type="button" className="entry" onClick={() => void go(issue)}>
                      <b>{say(words)}</b>
                      <small>{say(advice)}</small>
                    </button>
                    {repair ? (
                      <button type="button" className="link" onClick={() => void fix(issue)}>
                        {say(repair)}
                      </button>
                    ) : null}
                  </li>
                )
              })}
            </ul>
          </section>
        )
      })}
    </Pane>
  )
}
