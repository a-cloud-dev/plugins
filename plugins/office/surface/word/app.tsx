import { FileText, WrapText } from 'lucide-react'
import { useCallback, useEffect, useMemo, useState } from 'react'
import { offered } from '../core/fonts.ts'
import type { Params } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { speakerOf, useWords } from '../core/words.ts'
import type { App, Parts, Setting } from '../suite/app.ts'
import { inText } from '../suite/standing.ts'
import { useAloud } from './aloud.ts'
import { AloudBar } from './AloudBar.tsx'
import { correcting } from './correcting.ts'
import { DIALOGS } from './dialogs/index.ts'
import { loadRecipients } from './dialogs/recipients.tsx'
import { begin } from '../ui/begun.ts'
import { base64, choosePictures } from '../ui/files.ts'
import { insertChosen, printed } from './files.ts'
import { inkActions, NO_INK } from './ink.ts'
import { fitting, uncropped } from './Crop.tsx'
import type { Cropping, FrameState, Model, Pane, Style } from './model.ts'
import { Pages } from './Pages.tsx'
import { cssScale } from './painter.ts'
import { Side } from './panes/index.tsx'
import { Navigation } from './panes/Navigation.tsx'
import { Properties } from './Properties.tsx'
import { WordSession } from './session.ts'
import { tabsOf } from './tabs/index.ts'

const PANES = ['find', 'replace', 'comments', 'changes', 'spelling', 'accessibility', 'styles', 'altText', 'protect'] as const

function useLists(session: WordSession) {
  const [styles, setStyles] = useState<readonly Style[]>([])
  const [fonts, setFonts] = useState<readonly string[]>([])
  const [themes, setThemes] = useState<readonly string[]>([])
  const look = useStore(session.store, (state) => state.look)
  useEffect(() => {
    void session.ask<{ families: string[] }>('font.list', { all: true }).then((list) => setFonts(offered(list?.families ?? [])))
    void session.ask<string[]>('design.themes').then((list) => setThemes(list ?? []))
  }, [session])
  useEffect(() => void session.ask<Style[]>('surface.styles').then((list) => setStyles((held) => (list && JSON.stringify(list) !== JSON.stringify(held) ? list : held))), [session, look])
  return { styles, fonts, themes }
}

const PHONE = 700
const READING = 1.1

function useZoom(frame: FrameState, session: WordSession): number {
  const flows = useStore(session.store, (state) => state.view.flows)
  const pages = useStore(session.store, (state) => state.view.pages)
  const [size, setSize] = useState([innerWidth, innerHeight] as const)
  useEffect(() => {
    const read = () => setSize([innerWidth, innerHeight])
    addEventListener('resize', read)
    return () => removeEventListener('resize', read)
  }, [])
  if (!frame.fit) return frame.zoom
  if (flows) return size[0] < PHONE ? READING : 1
  const [width, height] = pages[0] ?? [595, 842]
  const room = size[0] - (frame.navigation && size[0] > PHONE ? 240 : 0) - (frame.pane && size[0] > PHONE ? 300 : 0) - (frame.ruler ? 54 : 32)
  const wide = room / cssScale(width)
  return Math.min(5, Math.max(0.1, frame.fit === 'width' ? Math.min(wide, 2.5) : Math.min(wide, (size[1] - 240) / cssScale(height))))
}

function useFrame(session: WordSession) {
  const [held, setHeld] = useState<FrameState>({ pane: null, navigation: false, ruler: innerWidth > PHONE, zoom: 1, fit: innerWidth < 860 ? 'width' : null, white: false, ink: NO_INK, cropping: null, before: null, remark: null })
  const setFrame = useCallback((change: Partial<FrameState>) => setHeld((before) => ({ ...before, ...change })), [])
  const zoom = useZoom(held, session)
  useEffect(() => {
    if (innerWidth < PHONE) void session.run('surface.flow', { width: innerWidth / cssScale(READING) })
  }, [session])
  const frame = useMemo(() => ({ ...held, zoom }), [held, zoom])
  return { frame, setFrame }
}

async function strip(session: WordSession, { id, preset }: Params): Promise<void> {
  const say = speakerOf(document.documentElement.lang)
  const title = preset === 'title' ? (await session.ask<{ title?: string }>('file.properties'))?.title : ''
  await session.run(String(id), { text: title || say(preset === 'title' ? ['[Document title]', '[Dokumenttitel]'] : ['[Type here]', '[Hier eingeben]']) })
  if (preset === 'title') await session.run('para.alignCenter')
  if (!title) await session.run('select.paragraph')
}

function ownActions(session: WordSession, frame: FrameState, setFrame: (change: Partial<FrameState>) => void, open: (name: string) => void): Parts['own'] {
  const crop = async () => {
    const cropping = await session.ask<Cropping>('surface.picture')
    const { zoom, fit } = frame
    const small = cropping && !cropping.turned && innerWidth < PHONE ? { zoom: fitting(cropping, innerWidth, zoom), fit: null, before: { zoom, fit } } : {}
    if (cropping && !cropping.turned) return setFrame({ cropping, ink: NO_INK, ...small })
    if (cropping) open('cropNumbers')
  }
  const pane = (name: Pane) => (params: Params) => setFrame({ pane: frame.pane === name && !params.open ? null : name })
  const change = (picture: Blob | undefined) => picture && void base64(picture).then((data) => session.run('picture.change', { data }))
  return {
    ...Object.fromEntries(PANES.map((name) => [name, pane(name)])),
    ...inkActions(session, frame.ink, (ink) => setFrame({ ink })),
    newComment: () => setFrame({ pane: 'comments', remark: begin(session, frame.remark) }),
    navigation: () => setFrame({ navigation: !frame.navigation }),
    whitePage: () => setFrame({ white: !frame.white }),
    ruler: () => setFrame({ ruler: !frame.ruler }),
    zoom: ({ fit, value }) => setFrame(fit ? { fit: fit as 'width' | 'page' } : { zoom: Number(value), fit: null }),
    strip: (params) => void strip(session, params),
    crop: () => (frame.cropping ? setFrame(uncropped(frame)) : void crop()),
    picture: () => choosePictures((files) => void insertChosen(session, files)),
    changePicture: () => choosePictures(([picture]) => change(picture)),
  }
}

const VIEWS = [
  { id: 'view.printLayout', mode: 'print', words: ['Print layout', 'Seitenlayout'], icon: FileText },
  { id: 'view.webLayout', mode: 'web', words: ['Flowing text, as wide as the window', 'Fließender Text, so breit wie das Fenster'], icon: WrapText },
] as const

function Views({ model }: { model: Model }) {
  const say = useWords()
  return (
    <span className="views">
      {VIEWS.map(({ id, mode, words, icon: Icon }) => (
        <button key={id} type="button" title={say(words)} aria-label={say(words)} aria-pressed={model.state.shown.mode === mode} onClick={() => model.run({ id, words })}>
          <Icon size={15} aria-hidden />
        </button>
      ))}
    </span>
  )
}

function Status({ model, page }: { model: Model; page: number }) {
  const say = useWords()
  const { status, view, look } = model.state
  const language = typeof look.lang === 'string' && look.lang ? new Intl.DisplayNames([say(['en', 'de'])], { type: 'language' }).of(look.lang) : null
  return (
    <>
      {view.flows ? null : <span>{say([`Page ${page + 1} of ${view.pages.length}`, `Seite ${page + 1} von ${view.pages.length}`])}</span>}
      <button type="button" onClick={() => model.run({ id: 'ui.wordCount', words: ['Word count', 'Wörter zählen'] })}>
        {status.selected > 0 ? say([`${status.selected} of ${status.words} words`, `${status.selected} von ${status.words} Wörtern`]) : say([`${status.words} words`, `${status.words} Wörter`])}
      </button>
      {language ? <span className="wide-only">{language}</span> : null}
      <Views model={model} />
      {status.tracking ? <span className="wide-only">{say(['Tracking changes', 'Änderungen werden verfolgt'])}</span> : null}
    </>
  )
}

function useWord({ session, state, dark, readOnly, field, run, keep }: Setting<WordSession>): Parts {
  const lists = useLists(session)
  const { frame, setFrame } = useFrame(session)
  const speaker = useAloud(session)
  const [page, setPage] = useState(0)
  const model: Model = { session, state, ...lists, frame, setFrame, dark, run, keep }
  const change = (pane: Pane | null) => {
    setFrame({ pane })
    if (!pane) field.current?.focus()
  }
  return {
    tabs: tabsOf(model),
    body: (
      <main>
        {frame.navigation ? <Navigation model={model} onClose={() => setFrame({ navigation: false })} /> : null}
        <Pages model={model} zoom={frame.zoom} dark={dark && !frame.white} readOnly={readOnly} field={field} onPage={setPage} />
        <AloudBar speaker={speaker} />
        <Side model={model} dark={dark} readOnly={readOnly} onChange={change} />
      </main>
    ),
    status: <Status model={model} page={page} />,
    zoom: frame.zoom,
    onZoom: (zoom) => setFrame({ zoom, fit: null }),
    properties: <Properties session={session} readOnly={readOnly} />,
    comments: frame.pane === 'comments',
    form: (name, params) => (name === 'recipients' ? loadRecipients(model) : (DIALOGS[name]?.(model, params) ?? null)),
    own: { ...ownActions(session, frame, setFrame, (name) => run({ id: `ui.${name}`, words: ['', ''] })), readAloud: () => void speaker.start() },
    pages: () => printed(session),
  }
}

export const WORD: App<WordSession> = {
  engine: 'word',
  correcting,
  session: WordSession,
  words: { back: ['Back to the document', 'Zurück zum Dokument'] },
  formats: [
    { extension: 'pdf', words: ['A PDF that looks the same everywhere', 'Ein PDF, das überall gleich aussieht'] },
    { extension: 'odt', keepsPassword: true, words: ['OpenDocument text', 'OpenDocument-Text'] },
    { extension: 'rtf', words: ['Rich text', 'Rich-Text'] },
    { extension: 'html', words: ['Web page', 'Webseite'] },
    { extension: 'md', words: ['Markdown', 'Markdown'] },
    { extension: 'txt', words: ['Plain text', 'Reiner Text'] },
  ],
  reading: new Set(['find', 'comments', 'changes', 'accessibility', 'readAloud', 'navigation', 'ruler', 'whitePage', 'zoom', 'wordCount']),
  shortcuts: { 'ui.bookmark': 'insert.bookmark' },
  keys: [
    { key: 'f7', plain: true, id: 'ui.spelling' },
    { key: 'f', shift: true, lang: 'de', id: 'format.bold' },
    { key: 'k', shift: true, lang: 'de', id: 'format.italic' },
    { key: 'u', shift: true, lang: 'de', id: 'format.underline' },
    { key: 'f', id: 'ui.find' },
    { key: 'h', id: 'ui.replace' },
    { key: 'k', id: 'ui.link' },
    { key: 'm', alt: true, id: 'ui.newComment' },
    { key: 'g', shift: true, id: 'ui.wordCount' },
    { key: 's', shift: true, alt: true, id: 'ui.styles' },
  ],
  named: { insertPicture: 'picture' },
  stand: inText,
  use: useWord,
}
