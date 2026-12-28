import type { Params } from '../core/session.ts'
import type { Parts } from '../suite/app.ts'
import { begin } from '../ui/begun.ts'
import { swapped } from '../ui/chartData.tsx'
import { aimed } from '../ui/Fold.tsx'
import { base64, chooseFiles, choosePictures } from '../ui/files.ts'
import { insertPicture } from './clipboard.ts'
import { colourParam } from './colours.tsx'
import { sectionNow } from './dialogs/slides.ts'
import type { Model, Pane } from './model.ts'
import { ACTIONS } from './names/shapes.ts'

type Own = Record<string, (params: Params) => void>

const PANES: readonly Pane[] = ['format', 'selection', 'animations', 'comments', 'find', 'replace', 'ideas', 'accessibility', 'spelling', 'background', 'altText']
const OPENERS: Readonly<Record<string, string>> = { font: 'format.fontDialog', paragraph: 'format.paragraphDialog', columns: 'format.columns', colours: 'design.colors', themeFonts: 'design.fonts' }

function picture({ session }: Model, id: string): void {
  choosePictures(([file]) => file && void base64(file).then((data) => session.run(id, id === 'shape.fill' ? { picture: data } : { data, name: file.name })))
}

function drawing(model: Model): Own {
  const { session, state } = model
  const { tool } = state.view.drawing
  const held = tool.kind === 'ink' ? tool : { mode: 'pen', width: 3, color: { r: 32, g: 32, b: 32, a: 255 } }
  const take = (next: Params, keep = false) => void session.run('office.tool', { tool: next, keep })
  const pen = ({ mode = held.mode, width = held.width, colour }: Params) => {
    const hex = typeof colour === 'string' ? hexOf(model, colour) : null
    const base = hex ? { r: hex[0], g: hex[1], b: hex[2], a: 255 } : mode === 'highlighter' && held.mode !== 'highlighter' ? { r: 255, g: 212, b: 0, a: 255 } : mode === 'pen' && held.mode === 'highlighter' ? { r: 32, g: 32, b: 32, a: 255 } : held.color
    take({ kind: 'ink', mode, width, color: { ...base, a: mode === 'highlighter' ? 110 : 255 } }, true)
  }
  return {
    pen,
    pointer: () => take({ kind: 'select' }),
    textBox: () => take({ kind: 'textBox' }),
    shape: ({ preset }) => {
      const action = ACTIONS[String(preset)]
      if (action) void session.run('insert.actionButton', { kind: action })
      else take({ kind: 'shape', preset })
    },
  }
}

function hexOf({ state }: Model, chosen: string): readonly [number, number, number] | null {
  const sent = colourParam(chosen)
  const order = ['bg1', 'tx1', 'bg2', 'tx2', 'accent1', 'accent2', 'accent3', 'accent4', 'accent5', 'accent6']
  const slot = typeof sent === 'string' ? sent : (sent as { scheme: string }).scheme
  const hex = slot.startsWith('#') ? slot.slice(1) : state.status.colours[order.indexOf(slot)]
  if (!hex) return null
  const { lumMod = 100, lumOff = 0 } = typeof sent === 'object' && sent ? (sent as { lumMod?: number; lumOff?: number }) : {}
  const part = (at: number) => Math.round((Number.parseInt(hex.slice(at, at + 2), 16) * lumMod) / 100 + (255 * lumOff) / 100)
  return [part(0), part(2), part(4)]
}

async function mergeCells({ session, tell }: Model): Promise<void> {
  const told = await session.ask<{ selection: { cells: readonly [shape: number, from: readonly [number, number], to: readonly [number, number]] | null } }>('document.inspect')
  const [, from, to] = told?.selection.cells ?? []
  if (!from || !to || from.join() === to.join()) return tell(['Drag over the cells to merge first.', 'Ziehe zuerst über die Zellen, die verbunden werden sollen.'])
  await session.run('table.merge', { from, to })
}

function table(model: Model): Own {
  const { session, state } = model
  const kind = state.status.shape?.data.kind
  return {
    mergeCells: () => void mergeCells(model),
    selectCells: ({ what }) => {
      const [row, col] = state.view.text?.cell ?? [0, 0]
      const [last, end] = [(kind?.rows ?? 1) - 1, (kind?.cols?.length ?? 1) - 1]
      const spans = { table: [[0, 0], [last, end]], row: [[row, 0], [row, end]], column: [[0, col], [last, col]] }[String(what)] ?? []
      void session.run('table.selectCells', { from: spans[0], to: spans[1] })
    },
    swapData: () => {
      const { categories = [], series = [] } = kind ?? {}
      void session.run('chart.data', swapped({ categories, series }))
    },
  }
}

function diagram(model: Model): Own {
  const { session, state, frame, change } = model
  const nodes = state.status.diagram?.nodes ?? []
  const index = Math.min(nodes.length - 1, frame.point ?? state.status.diagram?.point ?? nodes.length - 1)
  const move = (by: number) => {
    const to = index + by
    const [one, two] = [nodes[index], nodes[to]]
    if (!one || !two) return
    void session.run('smartArt.setNodes', { nodes: nodes.map((node, at) => (at === index ? two : at === to ? one : node)) }).then(() => change({ point: to }))
  }
  const step = (id: string) => () => void session.run(id, { index }).then(() => change({ point: index }))
  return {
    addPoint: ({ position = 'after' }) => void session.run('smartArt.addNode', { index, position, text: document.documentElement.lang.startsWith('de') ? 'Neu' : 'New' }),
    promote: step('smartArt.promote'),
    demote: step('smartArt.demote'),
    pointUp: () => move(-1),
    pointDown: () => move(1),
    resetDiagram: () => void session.run('smartArt.setNodes', { reset: true }),
    diagramText: () => change({ pane: frame.pane === 'diagram' ? null : 'diagram' }),
  }
}

function shows(model: Model): Own {
  const { change, state, frame, session, effects } = model
  const present = (from: number | null, presenter = frame.presenterView) => change({ presenting: { from, presenter, window: false } })
  const order = (by: number) => {
    const chosen = state.view.shapes.map(({ id }) => id)
    const now = effects.find(({ index }) => index === frame.effect) ?? effects.find(({ shape }) => chosen.includes(shape))
    if (now && effects[now.index + by]) void session.run('animation.move', { index: now.index, to: now.index + by }).then(() => change({ effect: now.index + by }))
  }
  return {
    show: () => present(null),
    showHere: () => present(state.view.slide),
    startShow: ({ from }) => present(typeof from === 'number' ? from : null),
    presenter: () => present(null, true),
    rehearse: () => change({ presenting: { from: null, presenter: false, window: false, rehearsal: true } }),
    clearTimings: () => void session.together(state.view.slides.flatMap(({ after }, index) => (after === null ? [] : [['transition.timing', { index, after: null }] as const]))),
    playShow: ({ name }) => {
      const before = state.status.show.customShow
      void session.run('show.setup', { custom: name }).then(() => change({ presenting: { from: null, presenter: frame.presenterView, window: false, after: before } }))
    },
    preview: () => change({ presenting: { from: state.view.slide, presenter: false, window: false, preview: true } }),
    earlier: () => order(-1),
    later: () => order(1),
  }
}

async function counted({ session, state, tell }: Model): Promise<void> {
  const slides = await Promise.all(state.view.slides.map((_, index) => session.ask<{ notes: string; shapes: readonly { text?: string }[] }>('slide.inspect', { index })))
  const words = (text: string) => text.split(/\s+/).filter(Boolean).length
  const [written, noted] = [slides.reduce((sum, slide) => sum + words((slide?.shapes ?? []).map(({ text = '' }) => text).join(' ')), 0), slides.reduce((sum, slide) => sum + words(slide?.notes ?? ''), 0)]
  tell([`${slides.length} slides, ${written} words, ${noted} words in the notes`, `${slides.length} Folien, ${written} Wörter, ${noted} Wörter in den Notizen`])
}

function views(model: Model): Own {
  const { change, frame, state, session } = model
  const pane = (name: Pane) => ({ open }: Params) => change({ pane: frame.pane === name && !open ? null : name })
  return {
    ...Object.fromEntries(PANES.map((name) => [name, pane(name)])),
    newComment: () => change({ pane: 'comments', remark: begin(session, frame.remark) }),
    'pane:format': () => change({ pane: 'format' }),
    ...Object.fromEntries(['sizePosition', 'dialog:sizePosition'].map((name) => [name, () => change({ pane: 'format', aim: aimed('size', frame.aim) })])),
    chartTitle: () => change({ pane: 'format', aim: aimed('title', frame.aim) }),
    mode: ({ mode }) => {
      if (state.view.target.kind !== 'slides') void session.run('view.closeMaster')
      change({ mode: mode as Model['frame']['mode'] })
    },
    toggle: ({ key }) => change({ [String(key)]: !frame[key as 'ruler'] }),
    notes: () => change({ notes: !frame.notes }),
    guides: ({ on }) => {
      change({ guides: on === true })
      if (on && !state.view.guides.length) void session.run('guide.add', { defaults: true })
    },
    zoom: ({ value }) => change({ fit: false, zoom: Number(value) }),
    fit: () => change({ fit: true }),
    statistics: () => void counted(model),
  }
}

const DECKS = '.pptx,.pptm,.potx,.ppsx'

export function ownActions(model: Model): Parts['own'] {
  const { session, change, frame, state } = model
  const reuse = () => chooseFiles(DECKS, ([file]) => file && void base64(file).then((data) => change({ pane: 'reuse', reuse: { name: file.name, data } })))
  return {
    ...Object.fromEntries(Object.entries(OPENERS).map(([name, id]) => [name, () => void session.run(id)])),
    ...views(model),
    ...drawing(model),
    ...table(model),
    ...diagram(model),
    ...shows(model),
    picture: () => choosePictures((files) => files.forEach((file) => void insertPicture(session, file))),
    fillPicture: () => picture(model, 'shape.fill'),
    changePicture: () => picture(model, 'picture.change'),
    video: () => chooseFiles('video/*', ([file]) => file && void base64(file).then((data) => session.run('insert.video', { data, name: file.name }))),
    audio: () => chooseFiles('audio/*', ([file]) => file && void base64(file).then((data) => session.run('insert.audio', { data, name: file.name }))),
    browseTheme: () => chooseFiles(`${DECKS},.thmx`, ([file]) => file && void base64(file).then((data) => session.run('design.browseTheme', { data, name: file.name }))),
    reuse: ({ choose }) => (frame.pane === 'reuse' && !choose ? change({ pane: null }) : reuse()),
    crop: () => change({ cropping: !frame.cropping && state.status.shape?.is === 'picture' }),
    removeSection: () => {
      const index = sectionNow(model)
      if (index !== null) void session.run('section.remove', { index })
    },
    deleteComments: () => void session.run('comment.delete', { all: true }),
  }
}
