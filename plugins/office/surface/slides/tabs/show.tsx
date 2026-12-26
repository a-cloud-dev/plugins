import { Accessibility, AppWindow, ArrowLeft, ArrowRight, BookOpen, Calculator, Check, EyeOff, Grid2x2, Hand, Highlighter, Languages, LayoutDashboard, LayoutPanelTop, ListTree, Lock, MessageSquare, MessageSquarePlus, MonitorPlay, MousePointer2, Eraser, PenLine, Play, Presentation, Printer, Rows3, Ruler, Settings2, Shapes, SpellCheck, StickyNote, Timer, Trash2, X, ZoomIn } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Tick } from '../../ui/Tick.tsx'
import { LANGUAGES } from '../../ui/languages.ts'
import { button, menu, type Control, type Entry, type Tab } from '../../ui/ribbon.ts'
import { DeckPalette } from '../colours.tsx'
import type { FrameState, Model } from '../model.ts'

const tick = (words: Words, on: boolean, onChange: (on: boolean) => void): Control => ({ kind: 'own', key: words[0], words, draw: () => <Tick words={words} on={on} onChange={onChange} /> })

export const show = (model: Model): Tab => {
  const { frame, change, state, outline, readOnly } = model
  const { show: setup } = state.status
  const setting = (words: Words, on: boolean, params: (on: boolean) => Record<string, unknown>) => tick(words, on, (to) => readOnly || model.run({ id: 'show.setup', params: params(to), words }))
  const shows: readonly Entry[] = [...outline.shows.map((name): Entry => ({ id: 'ui.playShow', params: { name }, words: [name, name], icon: Play })), ...(outline.shows.length ? [{ line: true } as const] : []), { id: 'ui.customShows', words: ['Custom shows…', 'Zielgruppenorientierte Präsentationen …'] }]
  return {
    key: 'show',
    words: ['Slide show', 'Bildschirmpräsentation'],
    groups: [
      {
        key: 'start',
        words: ['Start slide show', 'Präsentation starten'],
        icon: Play,
        blocks: [{ big: button('ui.show', ['From beginning', 'Von Beginn an'], Play) }, { big: button('ui.showHere', ['From current slide', 'Ab aktueller Folie'], MonitorPlay) }, { big: menu('', ['Custom show', 'Benutzerdefinierte Präsentation'], Presentation, shows) }],
      },
      {
        key: 'setup',
        words: ['Set up', 'Einrichten'],
        icon: Settings2,
        blocks: [
          { big: button('ui.setup', ['Set up slide show', 'Präsentation einrichten'], Settings2) },
          { big: button('slide.hide', ['Hide slide', 'Folie ausblenden'], EyeOff, { on: () => state.status.hidden }) },
          { big: menu('ui.rehearse', ['Rehearse timings', 'Anzeigedauern testen'], Timer, [{ id: 'ui.rehearse', words: ['Rehearse timings', 'Anzeigedauern testen'], icon: Timer }, { id: 'ui.clearTimings', words: ['Remove all timings', 'Alle Anzeigedauern entfernen'], icon: Trash2 }], { main: true }) },
          { stack: [setting(['Use timings', 'Anzeigedauern verwenden'], setup.useTimings, (useTimings) => ({ useTimings })), setting(['Loop until Esc', 'Wiederholen, bis Esc gedrückt wird'], setup.loopUntilEsc, (loop) => ({ loop })), setting(['Show animations', 'Animationen anzeigen'], !setup.withoutAnimation, (on) => ({ noAnimation: !on }))] },
        ],
      },
      { key: 'monitors', words: ['Monitors', 'Bildschirme'], icon: AppWindow, blocks: [{ big: button('ui.presenter', ['Presenter view', 'Referentenansicht'], AppWindow) }, { stack: [tick(['Use presenter view', 'Referentenansicht verwenden'], frame.presenterView, (presenterView) => change({ presenterView }))] }] },
    ],
  }
}

export const review = (model: Model): Tab => {
  const { frame, state } = model
  const language = state.view.text || state.view.shapes.length ? 'format.language' : 'format.languageAll'
  const languages: readonly Entry[] = [
    { heading: language === 'format.language' ? ['Of the chosen text', 'Des gewählten Textes'] : ['Of the whole presentation', 'Der ganzen Präsentation'] },
    ...LANGUAGES.map(([lang, words]): Entry => ({ id: language, params: { lang }, words })),
    { line: true },
    { id: language, params: { noProof: true }, words: ['Do not check this text', 'Diesen Text nicht prüfen'] },
  ]
  return {
    key: 'review',
    words: ['Review', 'Überprüfen'],
    groups: [
      { key: 'proofing', words: ['Proofing', 'Dokumentprüfung'], icon: Calculator, blocks: [{ big: button('ui.spelling', ['Spelling', 'Rechtschreibung'], SpellCheck, { on: () => frame.pane === 'spelling' }) }, { big: button('ui.statistics', ['Word count', 'Wörter zählen'], Calculator) }] },
      { key: 'language', words: ['Language', 'Sprache'], icon: Languages, blocks: [{ big: menu('', ['Language', 'Sprache'], Languages, languages) }] },
      { key: 'accessibility', words: ['Accessibility', 'Barrierefreiheit'], icon: Accessibility, blocks: [{ big: button('ui.accessibility', ['Check accessibility', 'Barrierefreiheit überprüfen'], Accessibility, { on: () => frame.pane === 'accessibility' }) }] },
      {
        key: 'comments',
        words: ['Comments', 'Kommentare'],
        icon: MessageSquare,
        blocks: [
          { big: button('ui.newComment', ['New comment', 'Neuer Kommentar'], MessageSquarePlus) },
          { stack: [menu('', ['Delete', 'Löschen'], Trash2, [{ id: 'ui.deleteComments', words: ['Delete all on this slide', 'Alle auf dieser Folie löschen'] }]), button('comment.prev', ['Previous', 'Vorheriger'], ArrowLeft), button('comment.next', ['Next', 'Nächster'], ArrowRight)] },
          { big: button('ui.comments', ['Show comments', 'Kommentare anzeigen'], MessageSquare, { on: () => frame.pane === 'comments' }) },
        ],
      },
      { key: 'protect', words: ['Protect', 'Schützen'], icon: Lock, blocks: [{ big: button('shape.lock', ['Lock object', 'Objekt sperren'], Lock) }] },
    ],
  }
}

export const view = (model: Model): Tab => {
  const { frame, change, state } = model
  const mode = (to: FrameState['mode'], words: Words, icon: typeof Rows3): Control => button('ui.mode', words, icon, { params: { mode: to }, on: () => frame.mode === to && state.view.target.kind === 'slides' })
  return {
    key: 'view',
    words: ['View', 'Ansicht'],
    groups: [
      { key: 'views', words: ['Presentation views', 'Präsentationsansichten'], icon: LayoutPanelTop, blocks: [{ big: mode('normal', ['Normal', 'Normal'], LayoutPanelTop) }, { stack: [mode('outline', ['Outline view', 'Gliederungsansicht'], ListTree), mode('sorter', ['Slide sorter', 'Foliensortierung'], Grid2x2), mode('reading', ['Reading view', 'Leseansicht'], BookOpen)] }] },
      { key: 'masters', words: ['Master views', 'Masteransichten'], icon: LayoutDashboard, blocks: [{ stack: [button('view.slideMaster', ['Slide master', 'Folienmaster'], LayoutDashboard), button('view.handoutMaster', ['Handout master', 'Handzettelmaster'], Printer), button('view.notesMaster', ['Notes master', 'Notizenmaster'], StickyNote)] }] },
      {
        key: 'shown',
        words: ['Show', 'Anzeigen'],
        icon: Ruler,
        blocks: [
          { stack: [tick(['Ruler', 'Lineal'], frame.ruler, (ruler) => change({ ruler })), tick(['Gridlines', 'Gitternetzlinien'], frame.gridlines, (gridlines) => change({ gridlines })), tick(['Guides', 'Führungslinien'], frame.guides, (on) => model.run({ id: 'ui.guides', params: { on }, words: ['Guides', 'Führungslinien'] }))] },
          { big: button('ui.notes', ['Notes', 'Notizen'], StickyNote, { on: () => frame.notes }) },
        ],
      },
      { key: 'zoom', words: ['Zoom', 'Zoom'], icon: ZoomIn, blocks: [{ big: menu('', ['Zoom', 'Zoom'], ZoomIn, [0.33, 0.5, 0.66, 1, 2, 4].map((value) => ({ id: 'ui.zoom', params: { value }, words: [`${Math.round(value * 100)} %`, `${Math.round(value * 100)} %`] as const, on: () => !frame.fit && Math.abs(frame.zoom - value) < 0.005 }))) }, { big: button('ui.fit', ['Fit to window', 'An Fenster anpassen'], Presentation, { on: () => frame.fit }) }] },
    ],
  }
}

const PENS: readonly (readonly [string, Words, typeof PenLine, number])[] = [
  ['pen', ['Pen', 'Stift'], PenLine, 3],
  ['highlighter', ['Highlighter', 'Textmarker'], Highlighter, 14],
  ['eraser', ['Eraser', 'Radierer'], Eraser, 14],
]

export const draw = (model: Model): Tab => {
  const { tool } = model.state.view.drawing
  const now = tool.kind === 'ink' ? tool.mode : null
  const width = tool.kind === 'ink' ? tool.width : null
  return {
    key: 'draw',
    words: ['Draw', 'Zeichnen'],
    groups: [
      {
        key: 'tools',
        words: ['Drawing tools', 'Zeichentools'],
        icon: PenLine,
        blocks: [{ big: button('ui.pointer', ['Select', 'Auswählen'], MousePointer2, { on: () => tool.kind === 'select' }) }, ...PENS.map(([mode, words, icon, wide]) => ({ big: button('ui.pen', words, icon, { params: { mode, width: wide }, on: () => now === mode }) }))],
      },
      {
        key: 'pen',
        words: ['Pen', 'Stift'],
        icon: Hand,
        blocks: [
          {
            stack: [
              menu('', ['Colour', 'Farbe'], PenLine, [{ key: 'colour', draw: (close) => <DeckPalette model={model} onChoose={(colour) => (close(), model.run({ id: 'ui.pen', params: { colour }, words: ['Colour', 'Farbe'] }))} /> }]),
              menu('', ['Thickness', 'Stärke'], Rows3, [1, 2, 3, 5, 8, 14, 20].map((points) => ({ id: 'ui.pen', params: { width: points }, words: [`${points} pt`, `${points} pt`] as const, on: () => width === points }))),
            ],
          },
        ],
      },
      { key: 'convert', words: ['Convert', 'Konvertieren'], icon: Shapes, blocks: [{ big: button('draw.inkToShape', ['Ink to shape', 'Freihand in Form'], Shapes) }] },
    ],
  }
}

export const masterTools = (model: Model): Tab => {
  const { target } = model.state.view
  const PLACES: readonly (readonly [string, Words])[] = [
    ['content', ['Content', 'Inhalt']],
    ['text', ['Text', 'Text']],
    ['picture', ['Picture', 'Bild']],
    ['chart', ['Chart', 'Diagramm']],
    ['table', ['Table', 'Tabelle']],
    ['media', ['Media', 'Medien']],
  ]
  const slides = target.kind === 'master' || target.kind === 'layout'
  return {
    key: 'master',
    words: slides ? ['Slide master', 'Folienmaster'] : target.kind === 'handout' ? ['Handout master', 'Handzettelmaster'] : ['Notes master', 'Notizenmaster'],
    context: true,
    groups: [
      ...(slides
        ? [
            { key: 'edit', words: ['Edit master', 'Master bearbeiten'] as Words, icon: LayoutDashboard, blocks: [{ big: button('master.insertLayout', ['Insert layout', 'Layout einfügen'], LayoutPanelTop) }, { stack: [button('ui.renameLayout', ['Rename', 'Umbenennen'], PenLine), button('master.deleteLayout', ['Delete', 'Löschen'], Trash2), button('master.preserve', ['Preserve', 'Beibehalten'], Check)] }] },
            { key: 'layout', words: ['Master layout', 'Masterlayout'] as Words, icon: Shapes, blocks: [{ big: menu('', ['Insert placeholder', 'Platzhalter einfügen'], Shapes, PLACES.map(([kind, words]) => ({ id: 'master.insertPlaceholder', params: { kind }, words }))) }] },
          ]
        : []),
      { key: 'close', words: ['Close', 'Schließen'], icon: X, blocks: [{ big: button('view.closeMaster', ['Close master view', 'Masteransicht schließen'], X) }] },
    ],
  }
}
