import type { Letter, Paper } from '../../surface/mail/types.ts'
import { fileTitle, full, headline, type Texts } from '../shared/format.ts'
import { written } from '../shared/people.ts'
import type { Attached, Contact, Message } from '../shared/types.ts'

export const pictureOf = (file: Attached) => `${file.key}-picture`

export function picturesOf(message: Message): Attached[] {
  return (message.body?.files ?? []).filter((file) => file.inside)
}

export const numbered = (files: Attached[]) => Object.fromEntries(files.map((file) => [String(file.index + 1), pictureOf(file)]))
export const keyed = (files: Attached[]) => Object.fromEntries(files.filter((file) => file.ready).map((file) => [pictureOf(file), pictureOf(file)]))

function letterOf(t: Texts, message: Message): Letter {
  const people = (label: string, all: Contact[]) => (all.length === 0 ? [] : [{ label, text: all.map(written).join(', ') }])
  const files = (message.body?.files ?? []).filter((file) => !file.inside).map((file) => fileTitle(file.name) || t('file.unnamed'))
  return {
    head: [
      ...people(t('from'), [message.from]),
      ...people(t('to'), message.to),
      ...people('Cc', message.cc),
      { label: t('date'), text: full(t, message.at) },
      ...(files.length === 0 ? [] : [{ label: t('attachments'), text: files.join(', ') }]),
    ],
    blocks: message.body?.blocks ?? [{ kind: 'paragraph', spans: [{ text: t('print.unloaded') }] }],
    pictures: numbered(picturesOf(message)),
  }
}

export function paperOf(t: Texts, subject: string, messages: Message[]): Paper {
  return { at: Date.now(), title: headline(subject) || t('subject.none'), missing: t('print.picture'), letters: messages.map((message) => letterOf(t, message)) }
}
