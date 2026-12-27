import type { SurfaceArea } from '@a-cloud/ui/surface'
import { useEffect, useMemo, useState, type ReactNode } from 'react'
import type { OpenFile } from '../core/file.ts'
import { NARROW, useNarrow } from '../core/narrow.ts'
import type { Saving } from '../core/saving.ts'
import type { Together } from '../core/together.ts'
import { Faces } from '../ui/Faces.tsx'
import { AboutDialog } from './AboutDialog.tsx'
import { useBar } from './bar.ts'
import { Controls } from './Controls.tsx'
import { Foot } from './Foot.tsx'
import { HostContext, newFrame, useFrame, useHost, type Host, type Panel } from './host.ts'
import { useKeys } from './keys.ts'
import { foundAgain, reached, sameComment } from './model.ts'
import { drawnOf } from './signature.ts'
import { Unsaved, Crashed, Cut, Lacking, Notices, Reading, Scripted, Signed, Told } from './Notices.tsx'
import { Organise } from './Organise.tsx'
import { Pages, QUIETLY, type Goer } from './Pages.tsx'
import { PressPanel } from './panels/PressPanel.tsx'
import { AccessPanel } from './panels/AccessPanel.tsx'
import { AllTools } from './panels/AllTools.tsx'
import { CombinePanel } from './panels/CombinePanel.tsx'
import { CommentPanel } from './panels/CommentPanel.tsx'
import { ComparePanel } from './panels/ComparePanel.tsx'
import { EditPanel } from './panels/EditPanel.tsx'
import { CompressPanel, ExportPanel } from './panels/ExportPanel.tsx'
import { FormPanel } from './panels/FormPanel.tsx'
import { ProtectPanel } from './panels/ProtectPanel.tsx'
import { BlackDialog, RedactPanel } from './panels/RedactPanel.tsx'
import { MarkDialogs } from './MarkDialogs.tsx'
import { Waiting } from './Where.tsx'
import { MeasurePanel } from './panels/MeasurePanel.tsx'
import { ScanPanel } from './panels/ScanPanel.tsx'
import { SignPanel } from './panels/SignPanel.tsx'
import { PlaceKeeper } from './place.ts'
import { PrintDialog } from './PrintDialog.tsx'
import { ReadingBar } from './Reading.tsx'
import { Quick } from './Quick.tsx'
import { RailButtons, RailPanel } from './Rail.tsx'
import { Search } from './Search.tsx'
import { useWords } from '../core/words.ts'
import type { Session } from './session.ts'
import { SignedDialog } from './SignedDialog.tsx'
import { stampOf } from './stamps.ts'
import { SignatureDialog } from './SignatureDialog.tsx'
import { GaugeDialog } from './GaugeDialog.tsx'
import { LinkDialog } from './LinkDialog.tsx'

type Props = { surface: SurfaceArea<OpenFile>; session: Session; saving: Saving; live: Together }

const PANELS: Partial<Record<Panel, () => ReactNode>> = { all: AllTools, comment: CommentPanel, sign: SignPanel, export: ExportPanel, compress: CompressPanel, protect: ProtectPanel, combine: CombinePanel, edit: EditPanel, form: FormPanel, redact: RedactPanel, compare: ComparePanel, access: AccessPanel, press: PressPanel, scan: ScanPanel, measure: MeasurePanel }

function hostOf({ surface, session, saving, live }: Props, goer: Goer): Host {
  const frame = newFrame({ signature: drawnOf(surface.data.signature), stamps: surface.data.stamps.map(stampOf), habits: surface.data.habits, page: surface.data.page })
  const host: Host = {
    surface,
    session,
    saving,
    live,
    file: surface.data,
    frame,
    place: new PlaceKeeper(frame, (page) => surface.send('place', page), surface.data.page),
    go: (to) => goer.current(to),
    follow: (to) => {
      if (reached(to)) return goer.current(to)
      if (to && 'url' in to) return host.frame.set({ link: to.url })
      session.refuse('link_refused')
    },
    print: () => host.frame.set({ dialog: 'print' }),
  }
  return host
}

function Middle({ goer }: { goer: Goer }) {
  const panel = useFrame((frame) => frame.panel)
  const { live } = useHost()
  const isNarrow = useNarrow()
  if (panel === 'pages') return <Organise isNarrow={isNarrow} />
  const Shown = panel ? PANELS[panel] : undefined
  return (
    <>
      {Shown ? <Shown /> : null}
      <div className="work">
        <Pages goer={goer} />
        {isNarrow ? null : <Quick />}
        <Faces live={live} />
        <Search />
        <ReadingBar />
      </div>
      <RailPanel />
      {isNarrow ? (
        <Foot />
      ) : (
        <div className="edge">
          <RailButtons />
          <Controls />
        </div>
      )}
    </>
  )
}

function useOneSheet({ frame }: Host): void {
  useEffect(() => {
    let { rail, panel } = frame.get()
    const small = matchMedia(NARROW)
    const look = () => {
      const now = frame.get()
      const newer = now.panel !== panel && now.rail === rail ? { rail: null } : { panel: null }
      ;({ rail, panel } = now)
      if (small.matches && now.rail && now.panel) frame.set(newer)
    }
    look()
    small.addEventListener('change', look)
    const leave = frame.subscribe(look)
    return () => (leave(), small.removeEventListener('change', look))
  }, [frame])
}

function Frame({ goer }: { goer: Goer }) {
  const host = useHost()
  const dialog = useFrame((frame) => frame.dialog)
  const reading = useFrame((frame) => frame.reading)
  useBar(host)
  useKeys(host, useWords())
  useOneSheet(host)
  useEffect(() => {
    const { place, saving } = host
    const stop = place.start()
    const hidden = () => void (document.visibilityState === 'hidden' && (place.now(), saving.now()))
    const left = () => (place.now(), void saving.now())
    document.addEventListener('visibilitychange', hidden)
    addEventListener('blur', left)
    return () => (stop(), document.removeEventListener('visibilitychange', hidden), removeEventListener('blur', left))
  }, [host])
  useEffect(() => host.surface.onFocus(() => document.querySelector<HTMLElement>('.pages, .organise [aria-current=page]')?.focus(QUIETLY)), [host])
  useEffect(() => {
    const { session, frame } = host
    session.onMerged = (was) => {
      const { comment, writing } = frame.get()
      const again = foundAgain(was.find((entry) => sameComment(entry, comment)), session.store.get().view.comments)
      frame.set({ piece: null, writer: null, comment: again, writing: again && writing, field: null, sheets: new Set() })
    }
    const { start } = session.store.get().view
    if (reached(start) && host.file.page === 0) host.go(start)
    if (session.guarded || (host.file.writable && session.hasFields)) void session.ready()
    else if (host.file.writable) void session.painter.first.then(() => session.warm())
  }, [host])
  return (
    <div className={`editor ${reading ? 'reading' : ''}`}>
      <Crashed />
      <Unsaved />
      <Cut />
      <Scripted />
      <Reading />
      <Lacking />
      <Signed />
      <Notices />
      <Waiting />
      <main>
        <h1 className="unseen">{host.file.name}</h1>
        <Middle goer={goer} />
      </main>
      <Told />
      <SignedDialog />
      <LinkDialog />
      <MarkDialogs />
      {dialog === 'signature' ? <SignatureDialog /> : null}
      {dialog === 'about' ? <AboutDialog /> : null}
      {dialog === 'print' ? <PrintDialog /> : null}
      {dialog === 'gauge' ? <GaugeDialog /> : null}
      {dialog === 'black' ? <BlackDialog /> : null}
    </div>
  )
}

export function Editor(props: Props) {
  const { surface, session, saving, live } = props
  const [goer] = useState<Goer>(() => ({ current: () => undefined }))
  const host = useMemo(() => hostOf({ surface, session, saving, live }, goer), [surface, session, saving, live, goer])
  return (
    <HostContext value={host}>
      <Frame goer={goer} />
    </HostContext>
  )
}
