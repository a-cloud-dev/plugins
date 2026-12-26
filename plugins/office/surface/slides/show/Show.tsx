import { ChevronLeft, ChevronRight, Eraser, Grid2x2, Highlighter, MousePointer2, PenLine, Presentation, X, Zap } from 'lucide-react'
import { useEffect, useMemo, useRef, useState, type CSSProperties, type MouseEvent } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import type { Model, Presenting } from '../model.ts'
import { Thumb } from '../Thumb.tsx'
import { Thumbs } from '../thumbs.ts'
import { Clips } from './Clips.tsx'
import { Ink, type Pen, type Strokes } from './ink.tsx'
import { Keep, keepInk } from './Keep.tsx'
import { Typed, type Command } from './keys.ts'
import { shownTime } from './pace.ts'
import { Rehearse, usePace } from './Rehearse.tsx'
import { useShow } from './run.ts'

const PENS: readonly (readonly [Pen['kind'], Words, typeof PenLine])[] = [
  ['arrow', ['Pointer', 'Zeiger'], MousePointer2],
  ['laser', ['Laser pointer', 'Laserpointer'], Zap],
  ['pen', ['Pen', 'Stift'], PenLine],
  ['highlighter', ['Highlighter', 'Textmarker'], Highlighter],
  ['eraser', ['Eraser', 'Radierer'], Eraser],
]
const COLOURS: Readonly<Record<string, string>> = { pen: '#e0301e', highlighter: '#ffd400' }

function Clock() {
  const say = useWords()
  const [start, setStart] = useState(() => Date.now())
  const [now, setNow] = useState(() => Date.now())
  useEffect(() => {
    const timer = setInterval(() => setNow(Date.now()), 1000)
    return () => clearInterval(timer)
  }, [])
  const gone = Math.max(0, Math.floor((now - start) / 1000))
  const two = (value: number) => String(value).padStart(2, '0')
  return (
    <div className="clock">
      <button type="button" title={say(['Start again at zero', 'Wieder bei null beginnen'])} onClick={() => (setStart(Date.now()), setNow(Date.now()))}>
        {two(Math.floor(gone / 3600))}:{two(Math.floor(gone / 60) % 60)}:{two(gone % 60)}
      </button>
      <time>{new Date(now).toLocaleTimeString(document.documentElement.lang, { hour: '2-digit', minute: '2-digit' })}</time>
    </div>
  )
}

function useFull(wanted: boolean, onLeft: () => void): void {
  const left = useRef(onLeft)
  left.current = onLeft
  useEffect(() => {
    if (!wanted) return
    let entered = false
    void document.documentElement.requestFullscreen?.().then(
      () => (entered = true),
      () => undefined,
    )
    const changed = () => entered && !document.fullscreenElement && left.current()
    document.addEventListener('fullscreenchange', changed)
    return () => {
      document.removeEventListener('fullscreenchange', changed)
      if (document.fullscreenElement) void document.exitFullscreen()
    }
  }, [wanted])
}

type Props = { model: Model; presenting: Presenting; onLeave: (slide: number | null) => void }

export function Show({ model, presenting, onLeave }: Props) {
  const say = useWords()
  const { session, outline, state } = model
  const { size, first, slides } = state.view
  const root = useRef<HTMLDivElement>(null)
  const canvas = useRef<HTMLCanvasElement>(null)
  const [presenter, setPresenter] = useState(presenting.presenter)
  const [cover, setCover] = useState<'black' | 'white' | null>(null)
  const [all, setAll] = useState(false)
  const [pen, setPen] = useState<Pen>({ kind: 'arrow', colour: '' })
  const [changed, setChanged] = useState(0)
  const strokes = useRef<Strokes>(new Map())
  const [asking, setAsking] = useState<'ink' | 'times' | null>(null)
  const typed = useRef(new Typed())
  const thumbs = useMemo(() => new Thumbs(session), [session])
  const last = useRef<number | null>(null)
  const drawn = () => !model.readOnly && [...strokes.current.values()].some(({ length }) => length)
  const finish = () => (drawn() ? setAsking('ink') : onLeave(last.current))
  const end = () => (pace ? setAsking('times') : finish())
  const { told, step, touch, draw } = useShow(session, presenting.from, canvas, () => end(), presenting.rehearsal)
  const pace = usePace(presenting.rehearsal === true, told, asking !== null)
  useEffect(() => void (pace && told?.ended && end()), [pace, told?.ended])
  const slide = told?.slide ?? presenting.from ?? 0
  const id = told?.id ?? 0
  last.current = told?.ended ? last.current : slide
  useFull(!presenting.preview && !presenting.window, end)
  useEffect(() => void root.current?.focus(), [])
  useEffect(() => void draw(), [presenter, draw])
  const notes = useNotes(model, slide, presenter)
  const leave = () => (all ? setAll(false) : pen.kind !== 'arrow' ? setPen({ kind: 'arrow', colour: '' }) : end())
  const follow = (command: Command) => {
    if ('step' in command) return void step(command.step, command.value)
    if ('pen' in command) return setPen({ kind: command.pen, colour: COLOURS[command.pen] ?? '' })
    if (command.do === 'leave') return leave()
    if (command.do === 'all') return setAll(!all)
    if (command.do === 'clear') return void (strokes.current.delete(id), setChanged((held) => held + 1))
    setCover(cover === command.do ? null : command.do)
  }
  const click = async (event: MouseEvent) => {
    if (cover) return setCover(null)
    const box = canvas.current?.getBoundingClientRect()
    if (told?.ended || !box?.width) return void step('next')
    const open = await touch(((event.clientX - box.left) / box.width) * size[0], ((event.clientY - box.top) / box.height) * size[1])
    if (open) model.run({ id: 'ui.openLink', params: { address: open }, words: ['Open link', 'Link öffnen'] })
  }
  const tools = (
    <Tools count={slides.length} shown={first + slide} pen={pen.kind} presenter={presenter} onStep={(kind) => void step(kind)} onPen={(kind) => follow({ pen: kind })} onAll={() => setAll(true)} onPresenter={() => setPresenter(!presenter)} onLeave={end} />
  )
  const next = told?.next ?? null
  return (
    <div
      ref={root}
      className={presenter ? 'show presenter' : 'show'}
      role="dialog"
      aria-modal
      aria-label={say(['Slide show', 'Bildschirmpräsentation'])}
      tabIndex={-1}
      style={{ '--wide': size[0] / size[1] } as CSSProperties}
      onKeyDown={(event) => {
        event.stopPropagation()
        if (asking) return void (event.key === 'Escape' && (setAsking(null), root.current?.focus()))
        if ((event.target as HTMLElement).closest('.all') && ['Enter', ' '].includes(event.key)) return
        const command = typed.current.read({ key: event.key, held: event.ctrlKey || event.metaKey }, slides.length - 1)
        if (!command) return
        event.preventDefault()
        follow(command)
      }}
    >
      {presenter ? <Clock /> : null}
      <div className="screen" onClick={(event) => void click(event)}>
        <div className="picture" style={{ aspectRatio: `${size[0]} / ${size[1]}` }}>
          <canvas ref={canvas} aria-label={say([`Slide ${first + slide}: ${outline.titles[slide] ?? ''}`, `Folie ${first + slide}: ${outline.titles[slide] ?? ''}`])} role="img" />
          {told && !told.ended ? <Clips session={session} slide={slide} id={id} /> : null}
          {pen.kind !== 'arrow' || strokes.current.get(id)?.length ? <Ink slide={id} pen={pen} strokes={strokes.current} changed={changed} onChange={() => setChanged((held) => held + 1)} /> : null}
        </div>
        {told?.ended ? <p>{say(['End of the show. Click to leave.', 'Ende der Präsentation. Zum Beenden klicken.'])}</p> : null}
        {cover ? <div className={`cover ${cover}`} /> : null}
      </div>
      {presenter ? (
        <aside>
          <h3>{say(['Next slide', 'Nächste Folie'])}</h3>
          {next === null ? <p className="soft">{say(['End of the show', 'Ende der Präsentation'])}</p> : <Thumb thumbs={thumbs} wanted={{ method: 'small', args: [next], stamp: String(slides[next]?.stamp) }} width={260} size={size} />}
          <h3>{say(['Notes', 'Notizen'])}</h3>
          <p className="spoken-notes">{notes || say(['No notes for this slide', 'Keine Notizen zu dieser Folie'])}</p>
        </aside>
      ) : null}
      {tools}
      {pace && !asking ? <Rehearse pace={pace} onNext={() => (void step('next'), root.current?.focus())} /> : null}
      {pace && asking === 'times' ? <Keep words={[`The show took ${shownTime(pace.all(performance.now()))}. Keep the time of each slide?`, `Die Präsentation hat ${shownTime(pace.all(performance.now()))} gedauert. Die Dauer jeder Folie behalten?`]} onKeep={() => void session.together(pace.steps(performance.now())).then(finish)} onDrop={finish} /> : null}
      {asking === 'ink' ? <Keep words={['Keep what you drew on the slides?', 'Deine Zeichnungen auf den Folien behalten?']} onKeep={() => void keepInk(session, strokes.current).then(() => onLeave(last.current))} onDrop={() => onLeave(last.current)} /> : null}
      {all ? (
        <div className="all" role="listbox" aria-label={say(['All slides', 'Alle Folien'])}>
          {(told?.order ?? []).map((index) => (
            <button key={index} type="button" role="option" aria-selected={index === slide} aria-label={`${first + index} ${outline.titles[index] ?? ''}`} onClick={() => (setAll(false), void step('to', index), root.current?.focus())}>
              <Thumb thumbs={thumbs} wanted={{ method: 'small', args: [index], stamp: String(slides[index]?.stamp) }} width={210} size={size} />
              <span>{first + index}</span>
            </button>
          ))}
        </div>
      ) : null}
    </div>
  )
}

function useNotes({ session, state }: Model, slide: number, wanted: boolean): string {
  const [notes, setNotes] = useState('')
  useEffect(() => {
    if (wanted) void session.ask<{ notes: string }>('slide.inspect', { index: slide }).then((told) => setNotes(told?.notes ?? ''))
  }, [session, slide, wanted, state.view.revision])
  return notes
}

type ToolProps = { count: number; shown: number; pen: Pen['kind']; presenter: boolean; onStep: (kind: 'next' | 'back') => void; onPen: (kind: Pen['kind']) => void; onAll: () => void; onPresenter: () => void; onLeave: () => void }

function Tools({ count, shown, pen, presenter, onStep, onPen, onAll, onPresenter, onLeave }: ToolProps) {
  const say = useWords()
  const act = (words: Words, Icon: typeof X, run: () => void, on?: boolean) => (
    <button type="button" title={say(words)} aria-label={say(words)} aria-pressed={on} onClick={run}>
      <Icon size={18} aria-hidden />
    </button>
  )
  return (
    <nav aria-label={say(['Show controls', 'Steuerung der Präsentation'])}>
      {act(['Previous', 'Zurück'], ChevronLeft, () => onStep('back'))}
      <output>
        {shown} / {count}
      </output>
      {act(['Next', 'Weiter'], ChevronRight, () => onStep('next'))}
      {PENS.map(([kind, words, Icon]) => (
        <span key={kind}>{act(words, Icon, () => onPen(kind), pen === kind)}</span>
      ))}
      {act(['All slides', 'Alle Folien'], Grid2x2, onAll)}
      {act(['Presenter view', 'Referentenansicht'], Presentation, onPresenter, presenter)}
      {act(['End the show', 'Präsentation beenden'], X, onLeave)}
    </nav>
  )
}
