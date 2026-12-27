import { AtSign, ChevronLeft, ChevronRight, ChevronsLeft, ChevronsRight, CircleCheck, Eye, FileCheck2, Filter, Hand, IdCard, ListPlus, Mail, Mails, Search, Split, StickyNote, UserRoundPen, Users } from 'lucide-react'
import { speakerOf } from '../../core/words.ts'
import { button, menu, type Action, type Entry, type Group, type Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'

const start = (model: Model): Group => {
  const kind = (value: string) => () => model.state.status.mail?.kind === value
  return {
    key: 'start',
    words: ['Start mail merge', 'Seriendruck starten'],
    icon: Mails,
    blocks: [
      {
        big: menu('', ['Start mail merge', 'Seriendruck starten'], Mails, [
          { id: 'mailings.start', params: { kind: 'letters' }, words: ['Letters, a new page for each recipient', 'Briefe, je Empfänger eine neue Seite'], on: kind('letters') },
          { id: 'mailings.start', params: { kind: 'directory' }, words: ['Directory, one below the other', 'Verzeichnis, alle untereinander'], on: kind('directory') },
          { id: 'ui.labels', words: ['Labels…', 'Etiketten …'] },
          { id: 'ui.envelopes', words: ['Envelope…', 'Umschlag …'] },
        ]),
      },
      {
        big: menu('', ['Select recipients', 'Empfänger auswählen'], Users, [
          { id: 'ui.newRecipients', words: ['Type a new list…', 'Neue Liste eingeben …'] },
          { id: 'ui.recipients', words: ['From a spreadsheet or CSV file…', 'Aus einer Tabelle oder CSV-Datei …'] },
        ]),
      },
      { stack: [button('ui.editRecipients', ['Edit recipient list', 'Empfängerliste bearbeiten'], UserRoundPen), button('ui.filterRecipients', ['Filter and sort', 'Filtern und sortieren'], Filter)] },
    ],
  }
}

const write = (model: Model): Group => {
  const fields = model.state.status.mail?.fields ?? []
  const entries: Entry[] = fields.length > 0 ? fields.map((field): Action => ({ id: 'mailings.insertField', params: { field }, words: [field, field] })) : [{ id: 'ui.addressBlock', words: ['Choose recipients first', 'Zuerst Empfänger auswählen'] }]
  return {
    key: 'write',
    words: ['Write & insert fields', 'Felder schreiben und einfügen'],
    icon: AtSign,
    blocks: [
      { big: button('ui.addressBlock', ['Address block', 'Adressblock'], IdCard) },
      { big: button('ui.greeting', ['Greeting line', 'Grußzeile'], Hand) },
      { big: menu('', ['Insert merge field', 'Seriendruckfeld einfügen'], ListPlus, entries) },
      { big: button('ui.mailRule', ['Rules', 'Regeln'], Split) },
    ],
  }
}

function Place({ model }: { model: Model }) {
  const { mail } = model.state.status
  const say = speakerOf(document.documentElement.lang)
  if (!mail || mail.records === 0) return <span className="soft">–</span>
  return (
    <button type="button" className="control" onClick={() => model.run({ id: 'ui.goToRecipient', words: ['Go to recipient', 'Gehe zu Empfänger'] })}>
      {say([`${mail.record} of ${mail.records}`, `${mail.record} von ${mail.records}`])}
    </button>
  )
}

const preview = (model: Model): Group => ({
  key: 'preview',
  words: ['Preview results', 'Ergebnisvorschau'],
  icon: Eye,
  blocks: [
    { big: button('mailings.preview', ['Preview results', 'Vorschau Ergebnisse'], Eye, { on: () => model.state.status.mail?.preview === true }) },
    {
      rows: [
        [
          button('mailings.first', ['First recipient', 'Erster Empfänger'], ChevronsLeft),
          button('mailings.previous', ['Previous recipient', 'Vorheriger Empfänger'], ChevronLeft),
          { kind: 'own', key: 'record', words: ['Recipient', 'Empfänger'], draw: () => <Place model={model} /> },
          button('mailings.next', ['Next recipient', 'Nächster Empfänger'], ChevronRight),
          button('mailings.last', ['Last recipient', 'Letzter Empfänger'], ChevronsRight),
        ],
        [button('ui.findRecipient', ['Find recipient', 'Empfänger suchen'], Search), button('ui.mailErrors', ['Check for errors', 'Auf Fehler überprüfen'], CircleCheck)],
      ],
    },
  ],
})

export const mailings = (model: Model): Tab => ({
  key: 'mailings',
  words: ['Mailings', 'Sendungen'],
  groups: [
    { key: 'create', words: ['Create', 'Erstellen'], icon: Mail, blocks: [{ big: button('ui.envelopes', ['Envelopes', 'Umschläge'], Mail) }, { big: button('ui.labels', ['Labels', 'Etiketten'], StickyNote) }] },
    start(model),
    write(model),
    preview(model),
    { key: 'finish', words: ['Finish', 'Fertig stellen'], icon: FileCheck2, blocks: [{ big: button('ui.mergeFinish', ['Finish & merge', 'Fertig stellen und zusammenführen'], FileCheck2) }] },
  ],
})
