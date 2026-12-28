import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { offered } from '../core/fonts.ts'
import { useStore } from '../core/store.ts'
import type { App, Parts, Setting } from '../suite/app.ts'
import { inSlides } from '../suite/standing.ts'
import { ownActions } from './actions.ts'
import { cutBy, wholeOf } from '../ui/crop.ts'
import { cropSteps, edgesOf } from './Crop.tsx'
import { correcting } from './correcting.ts'
import { DIALOGS } from './dialogs/index.ts'
import { FORMATS, printed } from './files.ts'
import { Masters } from './Masters.tsx'
import type { Designs, Effect, FrameState, Lists, Model, Named, Thing } from './model.ts'
import { Notes } from './Notes.tsx'
import { OutlineList } from './Outline.tsx'
import { Side } from './panes/index.tsx'
import { Properties } from './Properties.tsx'
import { Reading } from './Reading.tsx'
import { SlidesSession } from './session.ts'
import { Preview } from './show/Preview.tsx'
import { Show } from './show/Show.tsx'
import { Slides } from './Slides.tsx'
import { Stage } from './Stage.tsx'
import { Status } from './Status.tsx'
import { tabsOf } from './tabs/index.ts'
import type { Outline } from './types.ts'

const small = (): boolean => innerWidth < 700
const start = (): FrameState => ({ pane: null, mode: 'normal', list: true, notes: !small(), ruler: false, gridlines: false, guides: false, fit: true, zoom: 1, tint: '#bb4b29', presenting: null, presenterView: false, effect: null, cropping: false, point: null, reuse: null, told: null, remark: null, aim: null })

const EMPTY: Outline = { titles: [], sections: [], masters: [], shows: [], master: false }

type Animated = { shape: number; effect: string; class: string; start: string; durationMs: number; delayMs: number; option: string | null }

function useFixed(session: SlidesSession) {
  const [fixed, setFixed] = useState<Pick<Lists, 'fonts' | 'transitions' | 'animations'>>({ fonts: [], transitions: [], animations: [] })
  useEffect(() => {
    void Promise.all([session.engine.call<string[]>('fonts'), session.ask<Named[]>('transition.list'), session.ask<Named[]>('animation.list')]).then(([fonts, transitions, animations]) => setFixed({ fonts: offered(fonts), transitions: transitions ?? [], animations: animations ?? [] }))
  }, [session])
  return fixed
}

function useLists(session: SlidesSession): Lists {
  const fixed = useFixed(session)
  const [outline, setOutline] = useState<Outline>(EMPTY)
  const [slide, setSlide] = useState<{ effects: readonly Effect[]; items: readonly Thing[] }>({ effects: [], items: [] })
  const [designs, setDesigns] = useState<Designs | null>(null)
  const revision = useStore(session.store, (state) => state.view.revision)
  const at = useStore(session.store, (state) => state.view.slide)
  useEffect(() => {
    const timer = setTimeout(() => {
      void session.engine.call<Outline>('outline').then(setOutline)
      void Promise.all([session.ask<Animated[]>('animation.get'), session.ask<{ shapes: readonly Thing[] }>('slide.inspect')]).then(([effects, told]) =>
        setSlide({ effects: (effects ?? []).map(({ durationMs, delayMs, ...rest }, index) => ({ ...rest, index, name: '', duration: durationMs, delay: delayMs })), items: told?.shapes ?? [] }),
      )
    }, 60)
    return () => clearTimeout(timer)
  }, [session, revision, at])
  useEffect(() => {
    const timer = setTimeout(() => {
      void Promise.all([session.ask<Omit<Designs, 'variants' | 'variant'>>('design.themes'), session.ask<{ variants: unknown[]; current: number }>('design.variants')]).then(([themes, variants]) => themes && setDesigns({ ...themes, variants: variants?.variants ?? [], variant: variants?.current ?? 0 }))
    }, 400)
    return () => clearTimeout(timer)
  }, [session, outline.masters.length, session.store.get().status.colours.join()])
  return { ...fixed, outline, ...slide, designs }
}

function useWide(): readonly [(element: HTMLElement | null) => void, number] {
  const [width, setWidth] = useState(0)
  const [element, setElement] = useState<HTMLElement | null>(null)
  useLayoutEffect(() => {
    if (!element) return
    const read = () => setWidth(element.clientWidth)
    const watch = new ResizeObserver(read)
    watch.observe(element)
    read()
    return () => watch.disconnect()
  }, [element])
  return [setElement, width]
}

function Body({ model, onZoomed }: { model: Model; onZoomed: (zoom: number) => void }) {
  const { frame, state, change } = model
  const [area, width] = useWide()
  const slides = state.view.target.kind === 'slides'
  const thumb = small() ? 84 : 148
  if (slides && frame.mode === 'sorter') return <div ref={area} className="desk"><Slides model={model} grid width={small() ? Math.max(120, (width - 60) / 2) : Math.round(196 * Math.min(2, Math.max(0.5, frame.fit ? 1 : frame.zoom)))} /></div>
  if (slides && frame.mode === 'reading') return <div ref={area} className="desk">{width ? <Reading model={model} width={Math.min(1100, width - 24)} /> : null}</div>
  return (
    <>
      {!frame.list ? null : !slides && state.view.target.kind !== 'handout' && state.view.target.kind !== 'notesMaster' ? <Masters model={model} width={thumb} /> : slides && frame.mode === 'outline' ? <OutlineList model={model} /> : slides ? <Slides model={model} grid={false} width={thumb} /> : null}
      <div className="work">
        <Stage model={model} onZoomed={onZoomed} />
        {frame.notes && slides ? <Notes model={model} /> : null}
        {frame.presenting?.preview ? <Preview model={model} from={frame.presenting.from ?? 0} onDone={() => change({ presenting: null })} /> : null}
      </div>
    </>
  )
}

function cropRatio(model: Model, ratio: number): void {
  const place = model.state.status.shape?.place
  if (!place) return
  const whole = wholeOf(place, edgesOf(model))
  const wide = Math.min(whole.w, whole.h * ratio)
  const rect = { x: whole.x + (whole.w - wide) / 2, y: whole.y + (whole.h - wide / ratio) / 2, w: wide, h: wide / ratio }
  void model.session.together(cropSteps(place, rect, cutBy(rect, whole)))
}

function useSlides({ session, state, dark, readOnly, field, run }: Setting<SlidesSession>): Parts {
  const [frame, setFrame] = useState<FrameState>(start)
  const [zoom, setZoom] = useState(1)
  const change = useCallback((part: Partial<FrameState>) => setFrame((held) => ({ ...held, ...part })), [])
  const lists = useLists(session)
  const known = useRef<number | null>(null)
  const model: Model = { session, state, ...lists, frame, readOnly, dark, field, run, change, tell: (told) => change({ told }), focus: () => field.current?.focus({ preventScroll: true }) }
  useEffect(() => {
    if (!frame.told) return
    const timer = setTimeout(() => change({ told: null }), 8000)
    return () => clearTimeout(timer)
  }, [frame.told, change])
  useEffect(() => {
    const chosen = state.view.shapes[0]?.id ?? null
    if (known.current !== chosen) change({ cropping: false, point: null, effect: lists.effects.find(({ index, shape }) => index === frame.effect && shape === chosen)?.index ?? null })
    known.current = chosen
  }, [state.view.shapes[0]?.id])
  const { presenting } = frame
  const leave = (slide: number | null) => {
    change({ presenting: null })
    if (presenting?.after !== undefined) void session.run('show.setup', { custom: presenting.after ?? '' })
    if (slide !== null) void session.run('slide.go', { index: slide }).then(() => model.focus())
    else model.focus()
  }
  return {
    tabs: tabsOf(model),
    body: (
      <main>
        <Body model={model} onZoomed={setZoom} />
        <Side model={model} onChange={(pane) => (change({ pane }), pane || model.focus())} />
      </main>
    ),
    below: presenting && !presenting.preview ? <Show model={model} presenting={presenting} onLeave={leave} /> : null,
    status: <Status model={model} />,
    zoom,
    onZoom: (to) => change({ fit: false, zoom: to }),
    properties: <Properties session={session} readOnly={readOnly} />,
    comments: frame.pane === 'comments',
    form: (name, params) => DIALOGS[name]?.(model, params) ?? null,
    own: { ...ownActions(model), cropRatio: ({ ratio }) => cropRatio(model, Number(ratio)) },
    pages: () => printed(session),
  }
}

export const SLIDES: App<SlidesSession> = {
  engine: 'deck',
  correcting,
  session: SlidesSession,
  words: { back: ['Back to the presentation', 'Zurück zur Präsentation'] },
  formats: FORMATS,
  reading: new Set(['find', 'comments', 'selection', 'accessibility', 'mode', 'zoom', 'fit', 'notes', 'toggle', 'show', 'showHere', 'presenter', 'playShow', 'preview', 'statistics', 'animations']),
  shortcuts: {},
  keys: [
    { key: 'f7', plain: true, id: 'ui.spelling' },
    { key: 'f', shift: true, lang: 'de', id: 'format.bold' },
    { key: 'k', shift: true, lang: 'de', id: 'format.italic' },
    { key: 'u', shift: true, lang: 'de', id: 'format.underline' },
    { key: 'm', id: 'slide.new' },
    { key: 'f', id: 'ui.find' },
    { key: 'h', id: 'ui.replace' },
    { key: 'k', id: 'ui.link' },
    { key: 't', id: 'ui.font' },
    { key: 'g', id: 'arrange.group' },
    { key: 'g', shift: true, id: 'arrange.ungroup' },
    { key: 'm', alt: true, id: 'ui.newComment' },
  ],
  named: {},
  stand: inSlides,
  use: useSlides,
}
