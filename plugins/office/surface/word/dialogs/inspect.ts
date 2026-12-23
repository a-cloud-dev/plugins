import type { Words } from '../../core/words.ts'
import { check, said } from '../../ui/fields.ts'
import type { FormSpec } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import { send, type Make } from './send.ts'

type Found = { comments: number; revisions: number; properties: boolean; hiddenCount: number; headers: number }

const WORDS: Words = ['Inspect document', 'Dokument prüfen']

const kinds = ({ comments, revisions, properties, hiddenCount, headers }: Found): readonly (readonly [string, number | boolean, Words, Words])[] => [
  ['comments', comments, ['1 comment', '1 Kommentar'], [`${comments} comments`, `${comments} Kommentare`]],
  ['revisions', revisions, ['Tracked changes in 1 paragraph (they are accepted)', 'Nachverfolgte Änderungen in 1 Absatz (werden angenommen)'], [`Tracked changes in ${revisions} paragraphs (they are accepted)`, `Nachverfolgte Änderungen in ${revisions} Absätzen (werden angenommen)`]],
  ['properties', properties, ['Author and other properties', 'Autor und andere Eigenschaften'], ['Author and other properties', 'Autor und andere Eigenschaften']],
  ['hidden', hiddenCount, ['Hidden text in 1 place', 'Ausgeblendeter Text an 1 Stelle'], [`Hidden text in ${hiddenCount} places`, `Ausgeblendeter Text an ${hiddenCount} Stellen`]],
  ['headers', headers, ['1 header or footer', '1 Kopf- oder Fußzeile'], [`${headers} headers and footers`, `${headers} Kopf- und Fußzeilen`]],
]

const KEPT = ['headers']

const inspect: Make = async (model: Model): Promise<FormSpec> => {
  const answer = await model.session.ask<{ found: Found }>('file.inspect')
  const found = answer ? kinds(answer.found).filter(([, count]) => count) : []
  if (!found.length) return said(WORDS, ['Nothing found: no comments, no tracked changes, no hidden text and no author.', 'Nichts gefunden: keine Kommentare, keine nachverfolgten Änderungen, kein ausgeblendeter Text und kein Autor.'])
  if (model.state.status.tracking) return said(WORDS, ['Changes are being tracked. Stop tracking under Review first, then what is found can be removed.', 'Änderungen werden gerade verfolgt. Beende das zuerst unter Überprüfen, dann lässt sich das Gefundene entfernen.'])
  return {
    words: WORDS,
    note: ['This was found. What you tick is removed from the document; undo brings it back.', 'Das wurde gefunden. Was du ankreuzt, wird aus dem Dokument entfernt; Rückgängig holt es zurück.'],
    submit: ['Remove', 'Entfernen'],
    start: Object.fromEntries(found.map(([key]) => [key, !KEPT.includes(key)])),
    fields: found.map(([key, count, one, many]) => check(key, count === 1 ? one : many)),
    done: (values) => {
      const remove = found.map(([key]) => key).filter((key) => values[key])
      return remove.length ? send(model, 'file.inspect', { remove }) : Promise.resolve(null)
    },
  }
}

export const inspectDialogs: Readonly<Record<string, Make>> = { inspect }
