import { speakerOf } from '../../core/words.ts'
import { choice, text } from '../../ui/fields.ts'
import type { FormSpec } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import { send, type Make } from './send.ts'

const open = (model: Model): FormSpec => ({
  words: ['Stop protection', 'Schutz aufheben'],
  submit: ['Stop protection', 'Schutz aufheben'],
  note: ['This document may only be changed in part. Leave the password empty if there is none.', 'Dieses Dokument darf nur eingeschränkt bearbeitet werden. Lass das Kennwort leer, wenn es keines gibt.'],
  start: { password: '' },
  fields: [text('password', ['Password', 'Kennwort'], { secret: true })],
  done: async ({ password }) => ((await send(model, 'review.restrict', { stop: true, password })) ? speakerOf(document.documentElement.lang)(['The password is not right.', 'Das Kennwort stimmt nicht.']) : null),
})

const close = (model: Model): FormSpec => ({
  words: ['Restrict editing', 'Bearbeitung einschränken'],
  submit: ['Start protection', 'Schutz starten'],
  note: ['This keeps others from changing something by accident. Who may open the file is set under Share.', 'Das verhindert versehentliche Änderungen. Wer die Datei öffnen darf, legst du unter Teilen fest.'],
  start: { mode: 'readOnly', password: '', again: '' },
  fields: [
    choice('mode', ['Allowed is', 'Erlaubt ist'], [['readOnly', ['Only reading', 'Nur Lesen']], ['comments', ['Commenting', 'Kommentieren']], ['trackedChanges', ['Changes that are tracked', 'Änderungen, die nachverfolgt werden']], ['forms', ['Filling in forms', 'Formulare ausfüllen']]]),
    text('password', ['Password (may stay empty)', 'Kennwort (kann leer bleiben)'], { secret: true }),
    text('again', ['Password once more', 'Kennwort wiederholen'], { secret: true }),
  ],
  done: ({ mode, password, again }) => {
    if (password !== again) return Promise.resolve(speakerOf(document.documentElement.lang)(['The two passwords differ.', 'Die beiden Kennwörter sind verschieden.']))
    return send(model, 'review.restrict', { mode, ...(password ? { password } : {}) })
  },
})

const protect: Make = (model) => (model.state.status.protection ? open(model) : close(model))

export const protectDialogs: Readonly<Record<string, Make>> = { protect }
