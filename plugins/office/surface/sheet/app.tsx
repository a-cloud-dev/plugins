import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react'
import type { Params } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import type { App, Parts, Setting } from '../suite/app.ts'
import { inSheet } from '../suite/standing.ts'
import { aimed } from '../ui/Fold.tsx'
import { choosePictures } from '../ui/files.ts'
import { insertPicture } from './clipboard.ts'
import { DIALOGS } from './dialogs/index.ts'
import { Editing } from './editing.ts'
import { FormulaBar } from './FormulaBar.tsx'
import { Grid } from './Grid.tsx'
import type { Change, FrameState, Known, Model, Pane } from './model.ts'
import { areaNames, openLink } from './names.ts'
import { Side } from './panes/index.tsx'
import { Pointer } from './pointer.ts'
import { printed } from './print.ts'
import { Properties } from './Properties.tsx'
import { beginRemark } from './remark.ts'
import { SheetSession } from './session.ts'
import { SheetTabs } from './SheetTabs.tsx'
import { Stage } from './stage.ts'
import { Status } from './Status.tsx'
import { useSuggestions } from './Suggest.tsx'
import { tabsOf } from './tabs/index.ts'
import { nextError, traced } from './traced.ts'
import type { PageSetup } from './types.ts'
import { gridKey } from './typing.ts'

const PANES = ['find', 'replace', 'comments', 'names', 'functions', 'pivot', 'rules', 'watched', 'spelling', 'accessibility', 'altText'] as const
const START: FrameState = { pane: null, bar: 30, formulaBar: true, white: false, painter: false, menu: null, filter: null, list: false, renaming: null, arrows: [], rings: [], writing: null, told: null, remark: null, aim: null }

function useLists(session: SheetSession) {
  const [functions, setFunctions] = useState<readonly Known[]>([])
  const [recent, setRecent] = useState<readonly string[]>([])
  const [setup, setSetup] = useState<PageSetup | null>(null)
  const revision = useStore(session.store, (state) => state.view.revision)
  const sheet = useStore(session.store, (state) => state.view.sheet)
  useEffect(() => void session.ask<Known[]>('formulas.functions').then((list) => setFunctions((list ?? []).toSorted((one, two) => one.name.localeCompare(two.name)))), [session])
  useEffect(() => {
    const timer = setTimeout(() => {
      void session.ask<PageSetup>('pageLayout.pageSetup').then(setSetup)
      void session.ask<string[]>('formulas.recentlyUsed').then((list) => setRecent(list ?? []))
    }, 200)
    return () => clearTimeout(timer)
  }, [session, revision, sheet])
  return { functions, recent, setup }
}

function useParts(session: SheetSession, readOnly: boolean, latest: { current: { run: Setting<SheetSession>['run']; change: Model['change'] } | null }) {
  return useMemo(() => {
    const stage = new Stage(session)
    const editing = new Editing(session, document.documentElement.lang.startsWith('de'), readOnly)
    const pointer = new Pointer(
      stage,
      session,
      editing,
      {
        filter: (col, row) => latest.current?.change({ filter: { col, row } }),
        replace: (to) => latest.current?.run({ id: 'ui.moveCells', params: { to }, words: ['Move', 'Verschieben'] }),
        rim: () => latest.current?.run({ id: 'ui.headerFooter', words: ['Header and footer', 'Kopf- und Fußzeile'] }),
        link: (link) => latest.current?.run(openLink(link)),
        edit: (thing) => {
          const name = ['Line', 'Arrow'].includes(thing.shape ?? '') ? '' : thing.shape === 'Equation' ? 'equation' : { chart: 'chartTitles', shape: 'shapeText', image: 'objectSize' }[thing.kind]
          if (name) latest.current?.run({ id: `ui.${name}`, words: ['Edit', 'Bearbeiten'] })
        },
      },
      readOnly,
    )
    session.onTaken = (id, params) => latest.current?.run({ id: 'ui.pivotOver', params: { id, params }, words: ['Replace', 'Ersetzen'] })
    return { stage, editing, pointer }
  }, [session, readOnly, latest])
}

function ownActions(model: Model, stage: Stage): Parts['own'] {
  const { session, frame, change, editing, state } = model
  const pane = (name: Pane) => (params: Params) => change({ pane: frame.pane === name && !params.open ? null : name })
  return {
    ...Object.fromEntries(PANES.map((name) => [name, pane(name)])),
    zoom: ({ value }) => model.setZoom(Number(value)),
    zoomSelection: () => model.setZoom('selection'),
    formulaBar: () => change({ formulaBar: !frame.formulaBar }),
    barHeight: () => change({ bar: frame.bar > 30 ? 30 : 84 }),
    showCell: () => stage.reveal(state.view.cell.frame),
    extend: () => session.extend(!state.extending),
    findNext: () => (session.sought ? void session.findNext().then((found) => found || model.tell(['Nothing found.', 'Nichts gefunden.'])) : change({ pane: 'find' })),
    repeat: () => void session.again(),
    above: ({ value }) => void session.ask<string>('surface.above', { value: value === true }).then((text) => text && editing.begin(text, 'edit')),
    whitePage: () => change({ white: !frame.white }),
    picture: () => choosePictures((files) => files.forEach((file) => void insertPicture(session, file))),
    shapeText: ({ typed }) => {
      const { chosen } = state
      if (chosen?.kind === 'shape') change({ writing: { id: chosen.id, sheet: state.view.sheet, typed: String(typed ?? '') } })
    },
    objectSize: () => change({ pane: 'format', aim: aimed('size', frame.aim) }),
    chartTitles: () => change({ pane: 'format', aim: aimed('title', frame.aim) }),
    newComment: () => beginRemark(model, false),
    newNote: () => beginRemark(model, true),
    renameSheet: ({ sheet }) => change({ renaming: Number(sheet ?? state.view.sheet) }),
    painter: () => void session.run('edit.formatPainter').then(() => change({ painter: !frame.painter })),
    trace: ({ kind }) => void traced(session, String(kind)).then((arrows) => change({ arrows: [...frame.arrows, ...arrows] })),
    errors: () => void nextError(session).then((found) => found || model.tell(['There is no error on this sheet.', 'Auf diesem Blatt ist kein Fehler.'])),
    clearArrows: () => change({ arrows: [], rings: [] }),
    circleInvalid: () => void session.ask<{ invalid: string[] }>('data.circleInvalid').then((found) => change({ rings: model.ringsAt(found?.invalid ?? []) })),
    startFunction: ({ name }) => {
      if (editing.now) editing.put(`${name}(`, ...editing.now.caret)
      else editing.begin(`=${name}(`, 'edit')
    },
    putName: ({ name }) => {
      if (editing.now) editing.put(String(name), ...editing.now.caret)
      else editing.begin(`=${name}`, 'edit')
    },
    edit: ({ text }) => editing.begin(typeof text === 'string' ? text : null, 'edit'),
    message: ({ text }) => model.tell([String(text), String(text)]),
    selectName: ({ name }) => void session.run('edit.goTo', { reference: name }),
  }
}

function useSheet({ session, state, dark, readOnly, field, run, file }: Setting<SheetSession>): Parts {
  const say = useWords()
  const [frame, setFrame] = useState<FrameState>(START)
  const [zoom, setZoom] = useState(() => Math.min(4, Math.max(0.1, state.status.zoom / 100)))
  const change: Change = useCallback((part) => setFrame((held) => ({ ...held, ...(typeof part === 'function' ? part(held) : part) })), [])
  const latest = useRef<{ run: typeof run; change: typeof change } | null>(null)
  latest.current = { run, change }
  const { stage, editing, pointer } = useParts(session, readOnly, latest)
  useStore(editing.store, (held) => held)
  const lists = useLists(session)
  const suggestions = useSuggestions(editing, lists.functions, say(['en', 'de']) === 'de')
  useEffect(() => change({ arrows: [], rings: [] }), [state.view.sheet, change])
  useEffect(() => {
    if (!frame.told) return
    const timer = setTimeout(() => change({ told: null }), 8000)
    return () => clearTimeout(timer)
  }, [frame.told, change])
  const model: Model = {
    session, state, editing, ...lists, frame, dark, readOnly, zoom, run, change,
    setZoom: (to) => setZoom(Math.min(4, Math.max(0.1, to === 'selection' ? stage.fitting() : to))),
    drop: (files) => files.filter(({ type }) => type.startsWith('image/')).forEach((picture) => void insertPicture(session, picture)),
    ringsAt: (cells) => stage.ringsAt(cells),
    focus: () => field.current?.focus({ preventScroll: true }),
    tell: (told) => change({ told }),
  }
  const act = (id: string, params?: Params) => (id.startsWith('ui.') || DIALOGS[id] ? run({ id, params, words: ['', ''] }) : void session.run(id, params))
  const onKey = (event: KeyboardEvent) => {
    if (event.nativeEvent.isComposing || event.keyCode === 229) return
    const chosen = state.chosen
    const done =
      suggestions.press(event) ||
      (chosen && !editing.now && !readOnly && (event.key === 'Delete' || event.key === 'Backspace') && (void session.run('object.delete', chosen), true)) ||
      gridKey({ session, stage, editing, readOnly, run: act, list: () => (state.view.cell.list ? change({ list: true }) : stage.filtered(state.view.active) && change({ filter: { row: state.view.active[0], col: state.view.active[1] } })) }, event)
    if (done) {
      event.preventDefault()
      event.stopPropagation()
    }
  }
  return {
    tabs: tabsOf(model),
    body: (
      <main>
        <div className="work">
          {frame.formulaBar ? <FormulaBar model={model} onKey={onKey} /> : null}
          <Grid model={model} stage={stage} pointer={pointer} field={field} suggestions={suggestions} onKey={onKey} />
          <SheetTabs model={model} renaming={frame.renaming} onRename={(renaming) => (change({ renaming }), renaming === null && model.focus())} />
        </div>
        <Side model={model} onChange={(pane) => (change({ pane }), pane || model.focus())} />
      </main>
    ),
    status: <Status model={model} selected={areaNames(state.view.ranges)} />,
    zoom,
    onZoom: setZoom,
    properties: <Properties session={session} readOnly={readOnly} />,
    comments: frame.pane === 'comments',
    form: (name, params) => DIALOGS[name]?.(model, params) ?? null,
    own: ownActions(model, stage),
    pages: () => printed(session, stage.drawings, file.name),
  }
}

export const SHEET: App<SheetSession> = {
  engine: 'grid',
  session: SheetSession,
  words: { back: ['Back to the spreadsheet', 'Zurück zur Tabelle'] },
  formats: [
    { extension: 'pdf', words: ['A PDF with the pages as they print', 'Ein PDF mit den Seiten wie gedruckt'] },
    { extension: 'csv', words: ['Comma separated values, this sheet', 'Werte mit Trennzeichen, dieses Blatt'] },
    { extension: 'tsv', words: ['Tab separated values, this sheet', 'Werte mit Tabulator, dieses Blatt'] },
    { extension: 'html', words: ['Web page', 'Webseite'] },
  ],
  reading: new Set(['find', 'comments', 'names', 'watched', 'zoom', 'zoomSelection', 'formulaBar', 'whitePage', 'goTo', 'trace', 'clearArrows', 'selectName', 'statistics']),
  shortcuts: {},
  keys: [
    { key: 'f', id: 'ui.find' },
    { key: 'h', id: 'ui.replace' },
    { key: 'g', id: 'ui.goTo' },
    { key: 'k', id: 'ui.link' },
    { key: '1', id: 'ui.formatCells' },
    { key: 't', id: 'ui.table' },
    { key: 'v', alt: true, id: 'ui.pasteSpecial' },
    { key: 'f3', id: 'ui.names' },
    { key: 'f7', plain: true, id: 'ui.spelling' },
    { key: 'f2', shift: true, id: 'ui.newComment' },
    { key: 'f2', plain: true, shift: true, id: 'ui.newNote' },
  ],
  named: { insertPicture: 'picture', formatCells: 'formatCells', dataValidation: 'validation', newFormattingRule: 'ruleCell', insertName: 'putName', insertFunction: 'functions' },
  stand: inSheet,
  use: useSheet,
}
