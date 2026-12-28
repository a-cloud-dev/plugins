import { Fragment, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { OpenFile } from '../core/file.ts'
import type { Params, Request, Session } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { Backstage } from '../ui/Backstage.tsx'
import { HostContext } from '../ui/Control.tsx'
import type { Exporting, Format } from '../ui/Export.tsx'
import { Faces } from '../ui/Faces.tsx'
import type { AskAny } from '../ui/asking.ts'
import { FormDialog, type FormSpec } from '../ui/FormDialog.tsx'
import { Search } from '../ui/Search.tsx'
import { KeyTips } from '../ui/KeyTips.tsx'
import { Notices } from '../ui/Notices.tsx'
import { Opening } from '../ui/Opening.tsx'
import { Ribbon } from '../ui/Ribbon.tsx'
import { Refused } from '../ui/Refused.tsx'
import { useTabs } from '../ui/tabs.ts'
import { Zoom } from '../ui/Zoom.tsx'
import { useActions } from './actions.ts'
import { Early } from './early.ts'
import { useBar } from './bar.ts'
import type { App, Area, Parts } from './app.ts'
import { useOpened, type Opened } from './opened.ts'
import { Options } from './options.ts'
import { Vocabulary } from './vocabulary.ts'
import { OptionsPage } from './OptionsPage.tsx'
import { Protection } from './Protection.tsx'

type Props<S extends Session> = { app: App<S>; surface: Area; file: OpenFile; dark: boolean }
const LEAVING: Omit<FormSpec, 'done'> = {
  words: ['Leave without saving?', 'Ohne Speichern verlassen?'],
  note: ['Your changes are not saved and will be gone.', 'Deine Änderungen sind nicht gespeichert und gehen verloren.'],
  fields: [],
  start: {},
  submit: ['Leave', 'Verlassen'],
  danger: true,
}

const LONGEST_KEEP_MS = 2000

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

function Loaded<S extends Session>({ app, surface, file, dark, opened, options, vocabulary, requests, early }: Props<S> & { early: Early; opened: Opened<S>; options: Options | null; vocabulary: Vocabulary; requests: Requests }) {
  const say = useWords()
  const { session, saving } = opened
  const readOnly = !file.writable
  const isLocked = useStore(session.lock, ({ word }) => word !== null)
  const field = useRef<HTMLTextAreaElement>(null)
  const latest = useRef<Parts | null>(null)
  const [backstage, setBackstage] = useState(false)
  const { printing, print } = usePrinting(surface, latest)
  const keep = useCallback(() => session.finish().then(() => saving.now()), [session, saving])
  const common = useMemo(() => ({ file: () => void session.finish().then(() => setBackstage(true)), print: () => void session.finish().then(print), save: () => void keep(), learn: ({ word }: Params) => void vocabulary.add(session, String(word)), openLink: ({ address }: Params) => void surface.open(String(address)).catch(() => undefined) }), [print, keep, session, surface, vocabulary])
  const refocus = useCallback(() => field.current?.focus({ preventScroll: true }), [])
  const { form, isAsking, show, closeForm, open, run, host, press } = useActions({ app, session, readOnly, latest, field, dialog: surface.dialog as AskAny, back: refocus, common })
  const state = useStore(session.store, (held) => held) as ReturnType<S['store']['get']>
  const parts = app.use({ session, state, file, dark, readOnly, field, run, keep: (...made) => saving.made(...made) })
  latest.current = parts
  requests.current = (request) => request.open && void (request.open === 'address' ? open('openLink', request) : open(app.named[request.open] ?? request.open, request.params))
  const ribbon = useTabs(parts.tabs)
  useEffect(() => {
    session.sign(file.person)
    refocus()
    if (readOnly) early.end()
    else void early.give(() => field.current)
    return surface.onFocus(refocus)
  }, [session, file.person])
  useEffect(() => {
    const leave = () => void (document.hidden && saving.now())
    document.addEventListener('visibilitychange', leave)
    return () => document.removeEventListener('visibilitychange', leave)
  }, [saving])
  useEffect(() => surface.onStay?.(() => void keep()), [surface, keep])
  useEffect(() => {
    const look = () => saving.cut(!navigator.onLine)
    addEventListener('offline', look)
    addEventListener('online', look)
    return () => {
      removeEventListener('offline', look)
      removeEventListener('online', look)
    }
  }, [saving])
  useEffect(() => {
    if (backstage && !isAsking) document.querySelector<HTMLElement>('.backstage nav [aria-current]')?.focus()
  }, [backstage, isAsking])
  const home = async () => {
    const kept = keep()
    if (saving.shown !== 'offline') await Promise.race([kept, new Promise((over) => setTimeout(over, LONGEST_KEEP_MS))])
    if (!saving.unsaved) return surface.send('home')
    setBackstage(false)
    await show({ ...LEAVING, done: () => surface.send('home') })
  }
  useBar({ surface, saving, host, tabs: parts.tabs, comments: parts.comments, onHome: () => void home() })
  const close = (then?: () => void) => {
    setBackstage(false)
    then?.()
  }
  const own = file.name.split('.').pop()?.toLowerCase() ?? ''
  const written = ({ extension, special }: Format, choice: string) => () =>
    special ? session.engine.call<Uint8Array<ArrayBuffer>>(extension, JSON.stringify(special.params(choice))) : session.engine.call<Uint8Array<ArrayBuffer>>('save', extension === own ? file.name : `file.${extension}`)
  const part = ({ special }: Format) => (special ? say(special.part) : undefined)
  const exporting: Exporting = {
    own: { extension: own, words: ['The file as it is now', 'Die Datei, wie sie jetzt ist'] },
    formats: app.formats,
    isLocked,
    onExport: (format, choice) => saving.export(format.extension, written(format, choice), part(format)),
    onDevice: (format, choice) => saving.device(format.extension, written(format, choice), part(format)),
  }
  return (
    <HostContext value={host}>
      <div className={`editor ${app.engine}`} onKeyDownCapture={press}>
        <Ribbon tabs={parts.tabs} {...ribbon} onFile={() => setBackstage(true)} end={<Faces session={session} />} />
        <Notices saving={saving} name={file.name} />
        {parts.body}
        {parts.below}
        <footer className="status">
          {parts.status}
          <i />
          <Zoom zoom={parts.zoom} onZoom={parts.onZoom} />
        </footer>
        {backstage ? (
          <Backstage options={<OptionsPage options={options} vocabulary={vocabulary} session={session} />} name={file.name} back={app.words.back} exporting={exporting} onClose={() => close(refocus)} onHome={() => void home()} onCopy={() => void saving.copy()} onPrint={() => close(() => void print())}>
            <Protection session={session} saving={saving} name={file.name} readOnly={readOnly} ask={show} />
            <Fragment key={isAsking ? 'asking' : 'shown'}>{parts.properties}</Fragment>
          </Backstage>
        ) : null}
        {form ? <FormDialog spec={form} onClose={() => (closeForm(), refocus())} /> : null}
        {printing ? (
          <div className="toast" role="status">
            {say(['Pages are being prepared…', 'Seiten werden vorbereitet …'])}
          </div>
        ) : null}
        <KeyTips />
        <Search tabs={parts.tabs} onDone={refocus} />
        <Refused store={session.store} />
      </div>
    </HostContext>
  )
}

export function Shell<S extends Session>(props: Props<S>) {
  const requests = useRef<(request: Request) => void>(() => undefined)
  const { app, surface, file } = props
  const options = useMemo(() => (app.correcting ? new Options(app.correcting, file.options, (content) => surface.send('options', content)) : null), [app, surface])
  const vocabulary = useMemo(() => new Vocabulary(file.words, (learned) => surface.send('words', learned)), [surface])
  const orders = useCallback(() => [...(options?.orders() ?? []), ...vocabulary.orders()], [options, vocabulary])
  const early = useMemo(() => new Early(), [])
  const { step, reason, opened, again, tryPassword } = useOpened(app, surface, file, requests, orders)
  if (step === 'password' || step === 'failed' || step === 'unreached') early.drop()
  if (!opened) return <Opening file={props.file} assets={props.surface.assets} step={step} reason={reason} onHome={() => props.surface.send('home')} onAgain={again} onPassword={tryPassword} />
  return <Loaded key={opened.turn} {...props} options={options} vocabulary={vocabulary} opened={opened} requests={requests} early={early} />
}
