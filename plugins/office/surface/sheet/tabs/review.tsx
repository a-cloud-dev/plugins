import { ArrowLeft, ArrowRight, BarChart2, Lock, LockOpen, MessageSquare, MessageSquarePlus, SpellCheck, StickyNote, Trash2, PersonStanding } from 'lucide-react'
import { button, type Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'

export const review = ({ state, frame }: Model): Tab => ({
  key: 'review',
  words: ['Review', 'Überprüfen'],
  groups: [
    { key: 'proofing', words: ['Proofing', 'Dokumentprüfung'], icon: BarChart2, blocks: [{ big: button('ui.spelling', ['Spelling', 'Rechtschreibung'], SpellCheck, { on: () => frame.pane === 'spelling' }) }, { big: button('ui.statistics', ['Workbook statistics', 'Arbeitsmappen\u00ADstatistik'], BarChart2) }] },
    { key: 'accessibility', words: ['Accessibility', 'Barrierefreiheit'], icon: PersonStanding, blocks: [{ big: button('ui.accessibility', ['Check accessibility', 'Barrierefreiheit prüfen'], PersonStanding, { on: () => frame.pane === 'accessibility' }) }] },
    {
      key: 'comments',
      words: ['Comments', 'Kommentare'],
      icon: MessageSquare,
      blocks: [
        { big: button('ui.newComment', ['New comment', 'Neuer Kommentar'], MessageSquarePlus) },
        { stack: [button('review.deleteComment', ['Delete', 'Löschen'], Trash2), button('review.previousComment', ['Previous', 'Vorheriger'], ArrowLeft), button('review.nextComment', ['Next', 'Nächster'], ArrowRight)] },
        { stack: [button('ui.comments', ['Show comments', 'Kommentare anzeigen'], MessageSquare, { on: () => frame.pane === 'comments' }), button('ui.newNote', ['New note', 'Neue Notiz'], StickyNote)] },
      ],
    },
    {
      key: 'protect',
      words: ['Protect', 'Schützen'],
      icon: Lock,
      blocks: [
        { big: state.status.protected ? button('ui.unprotectSheet', ['Unprotect sheet', 'Blattschutz aufheben'], LockOpen) : button('ui.protectSheet', ['Protect sheet', 'Blatt schützen'], Lock) },
        { big: button('ui.protectWorkbook', ['Protect workbook', 'Arbeitsmappe schützen'], Lock) },
      ],
    },
  ],
})
