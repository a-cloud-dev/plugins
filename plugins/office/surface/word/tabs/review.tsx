import { Accessibility, AudioLines, Check, CheckCheck, ChevronLeft, ChevronRight, Languages, MessageSquare, MessageSquarePlus, MessageSquareX, PencilLine, Settings2, ShieldCheck, ShieldPlus, ShieldX, LockKeyhole, SpellCheck, Undo2, WholeWord } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Tab } from '../../ui/ribbon.ts'
import { canSpeak } from '../aloud.ts'
import type { Model } from '../model.ts'

const LANGUAGES: readonly (readonly [string, Words])[] = [
  ['de-DE', ['German', 'Deutsch']],
  ['en-GB', ['English (UK)', 'Englisch (Vereinigtes Königreich)']],
  ['en-US', ['English (US)', 'Englisch (USA)']],
  ['fr-FR', ['French', 'Französisch']],
  ['es-ES', ['Spanish', 'Spanisch']],
  ['it-IT', ['Italian', 'Italienisch']],
  ['pl-PL', ['Polish', 'Polnisch']],
]

export const review = (model: Model): Tab => ({
  key: 'review',
  words: ['Review', 'Überprüfen'],
  groups: [
    {
      key: 'proofing',
      words: ['Proofing', 'Dokumentprüfung'],
      icon: SpellCheck,
      blocks: [{ big: button('ui.spelling', ['Spelling', 'Rechtschreibung'], SpellCheck) }, { stack: [button('ui.wordCount', ['Word count', 'Wörter zählen'], WholeWord), button('review.proofing', ['Mark mistakes', 'Fehler markieren'], SpellCheck)] }],
    },
    ...(canSpeak() ? [{ key: 'speech', words: ['Speech', 'Sprachausgabe'] as const, icon: AudioLines, blocks: [{ big: button('ui.readAloud', ['Read aloud', 'Laut vorlesen'], AudioLines) }] }] : []),
    { key: 'accessibility', words: ['Accessibility', 'Barrierefreiheit'], icon: Accessibility, blocks: [{ big: button('ui.accessibility', ['Check accessibility', 'Barrierefreiheit überprüfen'], Accessibility, { on: () => model.frame.pane === 'accessibility' }) }] },
    {
      key: 'language',
      words: ['Language', 'Sprache'],
      icon: Languages,
      blocks: [{ big: menu('', ['Language', 'Sprache'], Languages, [...LANGUAGES.map(([lang, words]) => ({ id: 'review.language', params: { lang }, words, on: () => model.state.look.lang === lang })), { line: true }, { id: 'review.language', params: { noProof: true }, words: ['Do not check this text', 'Diesen Text nicht prüfen'] }]) }],
    },
    {
      key: 'comments',
      words: ['Comments', 'Kommentare'],
      icon: MessageSquare,
      blocks: [
        { big: button('ui.newComment', ['New comment', 'Neuer Kommentar'], MessageSquarePlus) },
        {
          stack: [
            menu('', ['Delete', 'Löschen'], MessageSquareX, [
              { id: 'review.deleteComment', words: ['Delete', 'Löschen'] },
              { id: 'review.deleteComment', params: { resolved: true }, words: ['Delete all resolved', 'Alle erledigten löschen'] },
              { id: 'review.deleteComment', params: { all: true }, words: ['Delete all', 'Alle löschen'] },
            ]),
            button('review.previousComment', ['Previous', 'Vorheriger'], ChevronLeft),
            button('review.nextComment', ['Next', 'Nächster'], ChevronRight),
          ],
        },
        { big: button('ui.comments', ['Show comments', 'Kommentare anzeigen'], MessageSquare, { on: () => model.frame.pane === 'comments' }) },
      ],
    },
    {
      key: 'tracking',
      words: ['Tracking', 'Nachverfolgung'],
      icon: PencilLine,
      blocks: [
        { big: button('review.trackChanges', ['Track changes', 'Änderungen nachverfolgen'], PencilLine, { on: () => model.state.status.tracking }) },
        { stack: [button('review.showMarkup', ['Show markup', 'Markup anzeigen'], Settings2), button('ui.changes', ['List of changes', 'Überarbeitungsbereich'], PencilLine, { on: () => model.frame.pane === 'changes' })] },
      ],
    },
    {
      key: 'changes',
      words: ['Changes', 'Änderungen'],
      icon: CheckCheck,
      blocks: [
        {
          big: menu('review.acceptAndNext', ['Accept', 'Annehmen'], Check, [
            { id: 'review.acceptAndNext', words: ['Accept and go on', 'Annehmen und weiter'] },
            { id: 'review.accept', words: ['Accept this change', 'Diese Änderung annehmen'] },
            { id: 'review.acceptAll', words: ['Accept all changes', 'Alle Änderungen annehmen'] },
            { id: 'review.acceptAll', params: { stopTracking: true }, words: ['Accept all and stop tracking', 'Alle annehmen und Nachverfolgung beenden'] },
          ], { main: true }),
        },
        {
          big: menu('review.rejectAndNext', ['Reject', 'Ablehnen'], Undo2, [
            { id: 'review.rejectAndNext', words: ['Reject and go on', 'Ablehnen und weiter'] },
            { id: 'review.reject', words: ['Reject this change', 'Diese Änderung ablehnen'] },
            { id: 'review.rejectAll', words: ['Reject all changes', 'Alle Änderungen ablehnen'] },
          ], { main: true }),
        },
        { stack: [button('review.previousChange', ['Previous', 'Vorherige'], ChevronLeft), button('review.nextChange', ['Next', 'Nächste'], ChevronRight)] },
      ],
    },
    {
      key: 'protect',
      words: ['Protect', 'Schützen'],
      icon: ShieldCheck,
      blocks: [
        { big: button('ui.protect', ['Restrict editing', 'Bearbeitung einschränken'], LockKeyhole, { on: () => model.state.status.protection !== null }) },
        {
          stack: [
            button('review.restrict', ['Everybody may edit the selection', 'Auswahl darf jeder bearbeiten'], ShieldPlus, { params: { exception: 'add' } }),
            button('review.restrict', ['Take exceptions back', 'Ausnahmen aufheben'], ShieldX, { params: { exception: 'removeAll' } }),
          ],
        },
      ],
    },
  ],
})
