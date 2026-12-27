import { ChevronDown, ChevronRight, EyeOff, MessageSquare, Sparkles, Star } from 'lucide-react'
import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useClipboard } from './clipboard.ts'
import { shownTime } from './show/pace.ts'
import type { Model } from './model.ts'
import { useAskedMenu } from '../ui/asked.ts'
import { sectionEntries, SlideMenu } from './Menu.tsx'
import { Seen } from './Others.tsx'
import { Thumb } from './Thumb.tsx'
import { Thumbs } from './thumbs.ts'
import type { SlideFacts, View } from './types.ts'

type Props = { model: Model; grid: boolean; width: number }

function useDragging({ session, readOnly }: Model) {
  const held = useRef<{ x: number; y: number; id: number } | null>(null)
  const [over, setOver] = useState<number | null>(null)
  const start = (event: PointerEvent, id: number) => {
    if (event.button === 0 && event.pointerType === 'mouse' && !readOnly) held.current = { x: event.clientX, y: event.clientY, id }
  }
  const move = (event: PointerEvent) => {
    if (!held.current || (over === null && Math.hypot(event.clientX - held.current.x, event.clientY - held.current.y) < 6)) return
    const under = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>('[data-slide]')
    if (!under) return
    const box = under.getBoundingClientRect()
    const beside = under.closest('.sorter') !== null
    const after = beside ? event.clientX > box.left + box.width / 2 : event.clientY > box.top + box.height / 2
    setOver(Number(under.dataset.slide) + (after ? 1 : 0))
  }
  const end = () => {
    const { picked, slides } = session.store.get().view
    const from = held.current?.id
    held.current = null
    if (over === null || from === undefined) return
    const ids = picked.includes(from) ? picked : [from]
    const to = slides.slice(0, over).filter(({ id }) => !ids.includes(id)).length
    setOver(null)
    void session.run('slide.move', { ids, to })
  }
  return { over, start, move, end }
}

type Mods = { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean }

const pick = ({ session }: Model, id: number, event: Mods) => {
  const { shiftKey } = event
  const mod = event.ctrlKey || event.metaKey
  return session.inTurn(async ({ slides, picked }) => {
    const index = slides.findIndex((slide) => slide.id === id)
    if (index < 0) return
    if (shiftKey) return session.run('slide.selectRange', { to: index })
    if (!mod) {
      await session.run('slide.go', { index })
      return picked.length > 1 && session.run('slide.selectSlides', { ids: [id] })
    }
    const ids = picked.includes(id) ? picked.filter((other) => other !== id) : [...picked, id]
    return ids.length && session.run('slide.selectSlides', { ids })
  })
}

const STEPS: Record<string, number> = { ArrowUp: -1, ArrowLeft: -1, PageUp: -1, ArrowDown: 1, ArrowRight: 1, PageDown: 1 }

type Act = (view: View, ids: readonly number[]) => unknown

function moving({ session, readOnly }: Model, event: KeyboardEvent): Act | null {
  const step = STEPS[event.key]
  const { shiftKey } = event
  const within = (index: number, { slides }: View) => Math.min(slides.length - 1, Math.max(0, index))
  const go = (index: number, view: View) => session.run('slide.go', { index: within(index, view) })
  if (step && (event.ctrlKey || event.metaKey) && !readOnly) return ({ slides }, ids) => session.run('slide.move', { ids, to: Math.max(0, slides.findIndex(({ id }) => id === ids[0]) + step) })
  if (step && shiftKey) return (view) => session.run('slide.selectRange', { to: within(view.slide + step, view) })
  if (step) return (view) => go(view.slide + step, view)
  if (event.key === 'Home') return (view) => go(0, view)
  if (event.key === 'End') return (view) => go(view.slides.length - 1, view)
  return null
}

function changing({ session, readOnly, change }: Model, event: KeyboardEvent, grid: boolean): Act | null {
  const { key, shiftKey } = event
  const mod = event.ctrlKey || event.metaKey
  if (key === 'Enter' && grid) return () => change({ mode: 'normal' })
  if (key === 'a' && mod) return () => session.run('edit.selectAll', { scope: 'slides' })
  if (key === 'F5') return ({ slide }) => change({ presenting: { from: shiftKey ? slide : null, presenter: false, window: false } })
  if (readOnly) return null
  if (key === 'Enter') return () => session.run('slide.new')
  if (key === 'Delete' || key === 'Backspace') return (_, ids) => session.run('slide.delete', { ids })
  if (key === 'd' && mod) return () => session.run('slide.duplicate')
  if ((key === 'z' || key === 'y') && mod) return () => session.run(key === 'z' && !shiftKey ? 'edit.undo' : 'edit.redo')
  return null
}

const keysFor = (model: Model, grid: boolean) => (event: KeyboardEvent) => {
  const act = moving(model, event) ?? changing(model, event, grid)
  if (!act) return
  event.preventDefault()
  void model.session.inTurn((view) => {
    const now = view.slides[view.slide]?.id ?? 0
    return act(view, view.picked.includes(now) ? view.picked : [now])
  })
}

function Marks({ facts, timed }: { facts: SlideFacts; timed: boolean }) {
  const say = useWords()
  const sign = (Icon: typeof Star, words: readonly [string, string]) => <Icon size={12} role="img" aria-label={say(words)} />
  return (
    <span className="marks">
      {facts.moves ? sign(Sparkles, ['Has a transition', 'Hat einen Übergang']) : null}
      {facts.animated ? sign(Star, ['Has animations', 'Hat Animationen']) : null}
      {facts.comments ? sign(MessageSquare, ['Has comments', 'Hat Kommentare']) : null}
      {facts.hidden ? sign(EyeOff, ['Hidden', 'Ausgeblendet']) : null}
      {timed && facts.after !== null ? <time title={say(['Shown for', 'Anzeigedauer'])}>{shownTime(facts.after)}</time> : null}
    </span>
  )
}

function useFolds(slides: readonly SlideFacts[]) {
  const [folded, setFolded] = useState<ReadonlySet<number>>(new Set())
  const toggle = (section: number) => setFolded((held) => (held.has(section) ? new Set([...held].filter((other) => other !== section)) : new Set([...held, section])))
  const rows = useMemo(() => {
    let section: number | null = null
    return slides.map((facts, index) => {
      if (facts.section !== null) section = facts.section
      return { facts, index, shown: section === null || !folded.has(section) }
    })
  }, [slides, folded])
  return { folded, toggle, rows }
}

export function Slides({ model, grid, width }: Props) {
  const say = useWords()
  const { session, state, outline, readOnly, change } = model
  const { view } = state
  const thumbs = useMemo(() => new Thumbs(session), [session])
  const others = useStore(session.near, (near) => near.others)
  const list = useRef<HTMLDivElement>(null)
  const [menu, setMenu] = useState<{ x: number; y: number } | null>(null)
  const askMenu = useAskedMenu()
  const { over, start, move, end } = useDragging(model)
  const { put, paste } = useClipboard(session, readOnly, true)
  const { folded, toggle, rows } = useFolds(view.slides)
  useEffect(() => void list.current?.querySelector(`[data-slide="${view.slide}"]`)?.scrollIntoView({ block: 'nearest', inline: 'nearest' }), [view.slide, grid])
  const context = (event: MouseEvent, index: number | null, section: number | null) => {
    event.preventDefault()
    if (index !== null && !view.picked.includes(view.slides[index]?.id ?? 0)) void pick(model, view.slides[index]?.id ?? 0, { shiftKey: false, ctrlKey: false, metaKey: false })
    if (section === null) setMenu({ x: event.clientX, y: event.clientY })
    else void askMenu(sectionEntries(section), event.nativeEvent, ['Section', 'Abschnitt']).catch(() => undefined)
  }
  return (
    <div
      ref={list}
      className={grid ? 'sorter' : 'slides'}
      role="listbox"
      tabIndex={0}
      aria-label={say(['Slides', 'Folien'])}
      aria-multiselectable
      onKeyDown={keysFor(model, grid)}
      onCopy={(event) => put(event, false)}
      onCut={(event) => put(event, true)}
      onPaste={paste}
      onPointerMove={move}
      onPointerUp={end}
      onPointerCancel={end}
    >
      {rows.map(({ facts, index, shown }) => (
        <div key={facts.id} className="row" style={{ display: shown || facts.section !== null ? undefined : 'none' }}>
          {facts.section === null ? null : (
            <button type="button" className="section" aria-expanded={!folded.has(facts.section)} onClick={() => toggle(facts.section ?? 0)} onContextMenu={(event) => context(event, null, facts.section)}>
              {folded.has(facts.section) ? <ChevronRight size={12} aria-hidden /> : <ChevronDown size={12} aria-hidden />}
              <span>{outline.sections[facts.section]?.name}</span>
              <small>{outline.sections[facts.section]?.slides}</small>
            </button>
          )}
          {shown ? (
            <div
              className={['slide', over === index && 'before', over === index + 1 && index === view.slides.length - 1 && 'after', facts.hidden && 'hidden'].filter(Boolean).join(' ')}
              role="option"
              data-slide={index}
              aria-selected={view.slide === index || (view.picked.includes(facts.id) && view.picked.includes(view.slides[view.slide]?.id ?? 0))}
              aria-current={view.slide === index}
              aria-label={say([`Slide ${view.first + index}: ${outline.titles[index] ?? ''}`, `Folie ${view.first + index}: ${outline.titles[index] ?? ''}`])}
              onPointerDown={(event) => start(event, facts.id)}
              onClick={(event) => void pick(model, facts.id, event)}
              onDoubleClick={() => grid && change({ mode: 'normal' })}
              onContextMenu={(event) => context(event, index, null)}
            >
              <b>{view.first + index}</b>
              <Thumb thumbs={thumbs} wanted={{ method: 'small', args: [index], stamp: String(facts.stamp) }} width={width} size={view.size} />
              <Marks facts={facts} timed={grid} />
              <Seen others={others} slide={index} />
            </div>
          ) : null}
        </div>
      ))}
      {menu ? <SlideMenu model={model} at={menu} onClose={() => setMenu(null)} /> : null}
    </div>
  )
}
