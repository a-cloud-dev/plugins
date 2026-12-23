import type { SurfaceArea } from '@a-cloud/ui/surface'
import { MessageSquare } from 'lucide-react'
import { useCallback, useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react'
import type { OpenFile } from '../core/file.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { Backstage } from '../ui/Backstage.tsx'
import { HostContext } from '../ui/Control.tsx'
import { FormDialog } from '../ui/FormDialog.tsx'
import { Conflict, Refused, TitleBar } from '../ui/Frame.tsx'
import { KeyTips } from '../ui/KeyTips.tsx'
import { Opening } from '../ui/Opening.tsx'
import { Ribbon } from '../ui/Ribbon.tsx'
import { Search } from '../ui/Search.tsx'
import { useTabs } from '../ui/tabs.ts'
import { Zoom } from '../ui/Zoom.tsx'
import { useActions, WINDOW_KEYS } from './actions.ts'
import { printed } from './files.ts'
import type { FrameState, Model, Style } from './model.ts'
import { useOpened, type Opened } from './opened.ts'
import { Pages } from './Pages.tsx'
import { cssScale } from './painter.ts'
import { Side } from './panes/index.tsx'
import { Navigation } from './panes/Navigation.tsx'
import { Properties } from './Properties.tsx'
import type { Request, WordSession } from './session.ts'
import { tabsOf } from './tabs/index.ts'

type Props = { surface: SurfaceArea<OpenFile>; file: OpenFile; dark: boolean }

const FORMATS = [
  { extension: 'pdf', words: ['A PDF that looks the same everywhere', 'Ein PDF, das überall gleich aussieht'] },
  { extension: 'odt', words: ['OpenDocument text', 'OpenDocument-Text'] },
  { extension: 'rtf', words: ['Rich text', 'Rich-Text'] },
  { extension: 'html', words: ['Web page', 'Webseite'] },
  { extension: 'md', words: ['Markdown', 'Markdown'] },
  { extension: 'txt', words: ['Plain text', 'Reiner Text'] },
] as const

function useLists(session: WordSession) {
  const [styles, setStyles] = useState<readonly Style[]>([])
  const [fonts, setFonts] = useState<readonly string[]>([])
  const [themes, setThemes] = useState<readonly string[]>([])
  const look = useStore(session.store, (state) => state.look)
  useEffect(() => {
    void session.ask<{ families: string[] }>('font.list', { all: true }).then((list) => setFonts(list?.families ?? []))
    void session.ask<string[]>('design.themes').then((list) => setThemes(list ?? []))
  }, [session])
  useEffect(() => void session.ask<Style[]>('styles.list').then((list) => setStyles((held) => (list && JSON.stringify(list) !== JSON.stringify(held) ? list : held))), [session, look])
  return { styles, fonts, themes }
}

function useZoom(frame: FrameState, session: WordSession): number {
  const pages = useStore(session.store, (state) => state.view.pages)
  const [size, setSize] = useState([innerWidth, innerHeight] as const)
  useEffect(() => {
    const read = () => setSize([innerWidth, innerHeight])
    addEventListener('resize', read)
    return () => removeEventListener('resize', read)
  }, [])
  if (!frame.fit) return frame.zoom
  const [width, height] = pages[0] ?? [595, 842]
  const room = size[0] - (frame.navigation && size[0] > 700 ? 240 : 0) - (frame.pane && size[0] > 700 ? 300 : 0) - 32
  const wide = room / cssScale(width)
  return Math.min(5, Math.max(0.1, frame.fit === 'width' ? Math.min(wide, 2.5) : Math.min(wide, (size[1] - 240) / cssScale(height))))
}

function usePrinting(session: WordSession, surface: Props['surface']) {
  const [printing, setPrinting] = useState(false)
  const print = useCallback(async () => {
    setPrinting(true)
    const holder = await printed(session)
    document.querySelector('.printed')?.remove()
    document.body.append(holder)
    setPrinting(false)
    addEventListener('afterprint', () => holder.remove(), { once: true })
    surface.print()
  }, [session, surface])
  return { printing, print }
}

function useWindowKeys(run: (id: string) => void) {
  return (event: KeyboardEvent) => {
    if (!(event.ctrlKey || event.metaKey)) return
    const found = WINDOW_KEYS.find(({ key, alt = false, shift = false }) => key === event.key.toLowerCase() && alt === event.altKey && shift === event.shiftKey)
    if (!found) return
    event.preventDefault()
    event.stopPropagation()
    run(found.id)
  }
}

function StatusBar({ model, page, onZoom }: { model: Model; page: number; onZoom: (zoom: number) => void }) {
  const say = useWords()
  const { status, view, look } = model.state
  const language = typeof look.lang === 'string' && look.lang ? new Intl.DisplayNames([say(['en', 'de'])], { type: 'language' }).of(look.lang) : null
  return (
    <footer className="status">
      <span>{say([`Page ${page + 1} of ${view.pages.length}`, `Seite ${page + 1} von ${view.pages.length}`])}</span>
      <button type="button" onClick={() => model.run({ id: 'ui.wordCount', words: ['Word count', 'Wörter zählen'] })}>
        {status.selected > 0 ? say([`${status.selected} of ${status.words} words`, `${status.selected} von ${status.words} Wörtern`]) : say([`${status.words} words`, `${status.words} Wörter`])}
      </button>
      {language ? <span className="wide-only">{language}</span> : null}
      {status.tracking ? <span className="wide-only">{say(['Tracking changes', 'Änderungen werden verfolgt'])}</span> : null}
      <i />
      <Zoom zoom={model.frame.zoom} onZoom={onZoom} />
    </footer>
  )
}

function useFrame(session: WordSession) {
  const [held, setHeld] = useState<FrameState>({ pane: null, navigation: false, ruler: innerWidth > 700, zoom: 1, fit: innerWidth < 860 ? 'width' : null })
  const setFrame = useCallback((change: Partial<FrameState>) => setHeld((before) => ({ ...before, ...change })), [])
  const zoom = useZoom(held, session)
  const frame = useMemo(() => ({ ...held, zoom }), [held, zoom])
  return { frame, setFrame }
}

function Loaded({ surface, file, dark, opened, requests }: Props & { opened: Opened; requests: { current: (request: Request) => void } }) {
  const say = useWords()
  const { session, saving } = opened
  const readOnly = !file.writable
  const state = useStore(session.store, (held) => held)
  const lists = useLists(session)
  const { frame, setFrame } = useFrame(session)
  const [page, setPage] = useState(0)
  const latest = useRef<Model | null>(null)
  const { printing, print } = usePrinting(session, surface)
  const save = useCallback(() => void saving.now(), [saving])
  const { form, setForm, file: files, setFile, field, open, run, host } = useActions({ session, readOnly, latest, setFrame, save, print: () => void print() })
  const model: Model = { session, state, ...lists, frame, run }
  latest.current = model
  requests.current = (request) => request.open && void open(request.open === 'insertPicture' ? 'picture' : request.open)
  const tabs = tabsOf(model)
  const ribbon = useTabs(tabs)
  const keys = useWindowKeys((id) => run({ id, words: ['', ''] }))
  useEffect(() => {
    void session.run('file.setAuthor', { name: file.person })
    field.current?.focus({ preventScroll: true })
  }, [session, field, file.person])
  const home = () => void saving.now().then(() => surface.send('home'))
  return (
    <HostContext value={host}>
      <div className="editor word" onKeyDownCapture={keys}>
        <TitleBar file={file} saving={saving} onHome={home}>
          <Search tabs={tabs} onDone={() => field.current?.focus()} />
          <button type="button" className="aside" title={say(['Comments', 'Kommentare'])} aria-pressed={frame.pane === 'comments'} onClick={() => void open('comments')}>
            <MessageSquare size={16} aria-hidden />
            <span>{say(['Comments', 'Kommentare'])}</span>
          </button>
        </TitleBar>
        <Ribbon tabs={tabs} {...ribbon} onFile={() => setFile(true)} />
        <Conflict saving={saving} />
        <main>
          {frame.navigation ? <Navigation model={model} onClose={() => setFrame({ navigation: false })} /> : null}
          <Pages model={model} zoom={frame.zoom} dark={dark} readOnly={readOnly} field={field} onPage={setPage} />
          <Side
            model={model}
            readOnly={readOnly}
            onChange={(pane) => {
              setFrame({ pane })
              if (!pane) field.current?.focus()
            }}
          />
        </main>
        <StatusBar model={model} page={page} onZoom={(zoom) => setFrame({ zoom, fit: null })} />
        {files ? (
          <Backstage name={file.name} formats={FORMATS} onClose={() => setFile(false)} onHome={home} onCopy={() => void saving.copy()} onPrint={() => (setFile(false), void print())} onExport={(extension) => saving.export(extension, () => session.engine.call('save', `file.${extension}`))}>
            <Properties session={session} readOnly={readOnly} />
          </Backstage>
        ) : null}
        {form ? <FormDialog spec={form} onClose={() => (setForm(null), field.current?.focus())} /> : null}
        {printing ? (
          <div className="toast" role="status">
            {say(['Pages are being prepared…', 'Seiten werden vorbereitet …'])}
          </div>
        ) : null}
        <KeyTips />
        <Refused store={session.store} />
      </div>
    </HostContext>
  )
}

export function WordEditor(props: Props) {
  const requests = useRef<(request: Request) => void>(() => undefined)
  const { step, reason, opened, tryPassword } = useOpened(props.surface, props.file, requests)
  if (!opened) return <Opening file={props.file} step={step} reason={reason} onHome={() => props.surface.send('home')} onPassword={tryPassword} />
  return <Loaded key={opened.turn} {...props} opened={opened} requests={requests} />
}
