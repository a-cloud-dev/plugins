import { MessageSquare, UserPlus } from 'lucide-react'
import { Fragment, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { OpenFile } from '../core/file.ts'
import type { Params, Request, Session } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { Backstage } from '../ui/Backstage.tsx'
import { HostContext } from '../ui/Control.tsx'
import type { Exporting } from '../ui/Export.tsx'
import { FormDialog, type FormSpec } from '../ui/FormDialog.tsx'
import { Refused, TitleBar } from '../ui/Frame.tsx'
import { KeyTips } from '../ui/KeyTips.tsx'
import { Notices } from '../ui/Notices.tsx'
import { Opening } from '../ui/Opening.tsx'
import { Ribbon } from '../ui/Ribbon.tsx'
import { Search } from '../ui/Search.tsx'
import { useTabs } from '../ui/tabs.ts'
import { Zoom } from '../ui/Zoom.tsx'
import { useActions } from './actions.ts'
import type { App, Area, Parts } from './app.ts'
import { useOpened, type Opened } from './opened.ts'
import { Options } from './options.ts'
import { OptionsPage } from './OptionsPage.tsx'

type Props<S extends Session> = { app: App<S>; surface: Area; file: OpenFile; dark: boolean }
const LEAVING: Omit<FormSpec, 'done'> = {
  words: ['Leave without saving?', 'Ohne Speichern verlassen?'],
  note: ['Your changes are not saved and will be gone.', 'Deine Änderungen sind nicht gespeichert und gehen verloren.'],
  fields: [],
  start: {},
  submit: ['Leave', 'Verlassen'],
}

type Requests = { current: (request: Request) => void }

function usePrinting(surface: Area, latest: { current: Parts | null }) {
  const [printing, setPrinting] = useState(false)
  const print = useCallback(async () => {
    if (!latest.current) return
    setPrinting(true)
    const holder = await latest.current.pages()
    document.querySelector('.printed')?.remove()
    document.body.append(holder)
    setPrinting(false)
    addEventListener('afterprint', () => holder.remove(), { once: true })
    surface.print()
  }, [surface, latest])
  return { printing, print }
}

function Loaded<S extends Session>({ app, surface, file, dark, opened, options, requests }: Props<S> & { opened: Opened<S>; options: Options | null; requests: Requests }) {
  const say = useWords()
  const { session, saving } = opened
  const readOnly = !file.writable
  const field = useRef<HTMLTextAreaElement>(null)
  const latest = useRef<Parts | null>(null)
  const [backstage, setBackstage] = useState(false)
  const { printing, print } = usePrinting(surface, latest)
  const keep = useCallback(() => session.finish().then(() => saving.now()), [session, saving])
  const common = useMemo(() => ({ file: () => void session.finish().then(() => setBackstage(true)), print: () => void session.finish().then(print), save: () => void keep(), openLink: ({ address }: Params) => void surface.open(String(address)).catch(() => undefined) }), [print, keep, session, surface])
  const { form, setForm, open, run, host, press } = useActions({ app, session, readOnly, latest, field, common })
  const state = useStore(session.store, (held) => held) as ReturnType<S['store']['get']>
  const parts = app.use({ session, state, file, dark, readOnly, field, run, keep: (...made) => saving.made(...made) })
  latest.current = parts
  requests.current = (request) => request.open && void (request.open === 'address' ? open('openLink', request) : open(app.named[request.open] ?? request.open, request.params))
  const ribbon = useTabs(parts.tabs)
  const refocus = () => field.current?.focus({ preventScroll: true })
  useEffect(() => {
    session.sign(file.person)
    refocus()
    return surface.onFocus(refocus)
  }, [session, file.person])
  useEffect(() => {
    const leave = () => void (document.hidden && saving.now())
    document.addEventListener('visibilitychange', leave)
    return () => document.removeEventListener('visibilitychange', leave)
  }, [saving])
  useEffect(() => {
    if (backstage && !form) document.querySelector<HTMLElement>('.backstage nav [aria-current]')?.focus()
  }, [backstage, form])
  const home = async () => {
    await keep()
    const { state: kept, edited } = saving.store.get()
    if (!edited || (kept !== 'held' && kept !== 'conflict')) return surface.send('home')
    setBackstage(false)
    setForm({ ...LEAVING, done: () => surface.send('home') })
  }
  const about = () => void keep().then(() => surface.send('file'))
  const close = (then?: () => void) => {
    setBackstage(false)
    then?.()
  }
  const own = file.name.split('.').pop()?.toLowerCase() ?? ''
  const written = (extension: string) => () => session.engine.call<Uint8Array<ArrayBuffer>>('save', extension === own ? file.name : `file.${extension}`)
  const exporting: Exporting = {
    own: { extension: own, words: ['The file as it is now', 'Die Datei, wie sie jetzt ist'] },
    formats: app.formats,
    onExport: (extension) => saving.export(extension, written(extension)),
    onDevice: (extension) => saving.device(extension, written(extension)),
  }
  return (
    <HostContext value={host}>
      <div className={`editor ${app.engine}`} onKeyDownCapture={press}>
        <TitleBar file={file} saving={saving} onHome={() => void home()} onFile={about}>
          <Search tabs={parts.tabs} onDone={refocus} />
          <button type="button" className="aside" title={say(['Comments', 'Kommentare'])} aria-pressed={parts.comments} onClick={() => void open('comments')}>
            <MessageSquare size={16} aria-hidden />
            <span>{say(['Comments', 'Kommentare'])}</span>
          </button>
          <button type="button" className="aside" title={say(['Share, rename, earlier versions, download', 'Teilen, umbenennen, frühere Fassungen, herunterladen'])} onClick={about}>
            <UserPlus size={16} aria-hidden />
            <span>{say(['Share', 'Teilen'])}</span>
          </button>
        </TitleBar>
        <Ribbon tabs={parts.tabs} {...ribbon} onFile={() => setBackstage(true)} />
        <Notices saving={saving} name={file.name} />
        {parts.body}
        {parts.below}
        <footer className="status">
          {parts.status}
          <i />
          <Zoom zoom={parts.zoom} onZoom={parts.onZoom} />
        </footer>
        {backstage ? (
          <Backstage options={options ? <OptionsPage options={options} session={session} /> : undefined} name={file.name} back={app.words.back} exporting={exporting} onClose={() => close(refocus)} onHome={() => void home()} onCopy={() => void saving.copy()} onPrint={() => close(() => void print())}>
            <Fragment key={form ? 'asking' : 'shown'}>{parts.properties}</Fragment>
          </Backstage>
        ) : null}
        {form ? <FormDialog spec={form} onClose={() => (setForm(null), refocus())} /> : null}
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

export function Shell<S extends Session>(props: Props<S>) {
  const requests = useRef<(request: Request) => void>(() => undefined)
  const { app, surface, file } = props
  const options = useMemo(() => (app.correcting ? new Options(app.correcting, file.options, (content) => surface.send('options', content)) : null), [app, surface])
  const prepare = useCallback((session: S) => options?.apply(session) ?? Promise.resolve(), [options])
  const { step, reason, opened, again, tryPassword } = useOpened(app, surface, file, requests, prepare)
  if (!opened) return <Opening file={props.file} step={step} reason={reason} onHome={() => props.surface.send('home')} onAgain={again} onPassword={tryPassword} />
  return <Loaded key={opened.turn} {...props} options={options} opened={opened} requests={requests} />
}
