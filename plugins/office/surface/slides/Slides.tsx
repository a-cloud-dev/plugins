import { ChevronDown, ChevronRight, EyeOff, MessageSquare, Sparkles, Star } from 'lucide-react'
import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type MouseEvent, type PointerEvent } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useClipboard } from './clipboard.ts'
import { shownTime } from './show/pace.ts'
import type { Model } from './model.ts'
import { SlideMenu } from './Menu.tsx'
import { Seen } from './Others.tsx'
import { Thumb } from './Thumb.tsx'
import { Thumbs } from './thumbs.ts'
import type { SlideFacts } from './types.ts'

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

function pick({ session, state }: Model, index: number, event: { shiftKey: boolean; ctrlKey: boolean; metaKey: boolean }): void {
  const { slides, picked } = state.view
  const id = slides[index]?.id ?? 0
  if (event.shiftKey) return void session.run('slide.selectRange', { to: index })
  if (!event.ctrlKey && !event.metaKey) return void session.run('slide.go', { index }).then(() => picked.length > 1 && session.run('slide.selectSlides', { ids: [id] }))
  const ids = picked.includes(id) ? picked.filter((other) => other !== id) : [...picked, id]
  if (ids.length) void session.run('slide.selectSlides', { ids })
}

function keysFor(model: Model, grid: boolean) {
  const { session, readOnly, state, change } = model
  return (event: KeyboardEvent) => {
    const { slide, picked, slides } = state.view
    const now = slides[slide]?.id ?? 0
    const ids = picked.includes(now) ? picked : [now]
    const mod = event.ctrlKey || event.metaKey
    const step = { ArrowUp: -1, ArrowLeft: -1, PageUp: -1, ArrowDown: 1, ArrowRight: 1, PageDown: 1 }[event.key]
    const go = (index: number) => void session.run('slide.go', { index: Math.min(slides.length - 1, Math.max(0, index)) })
    const done = () => {
      if (step && mod && !readOnly) return session.run('slide.move', { ids, to: Math.max(0, slides.findIndex(({ id }) => id === ids[0]) + step) })
      if (step && event.shiftKey) return session.run('slide.selectRange', { to: Math.min(slides.length - 1, Math.max(0, slide + step)) })
      if (step) return go(slide + step)
      if (event.key === 'Home') return go(0)
      if (event.key === 'End') return go(slides.length - 1)
      if (event.key === 'Enter' && grid) return change({ mode: 'normal' })
      if (event.key === 'a' && mod) return session.run('edit.selectAll', { scope: 'slides' })
      if (event.key === 'F5') return change({ presenting: { from: event.shiftKey ? slide : null, presenter: false, window: false } })
      if (readOnly) return false
      if (event.key === 'Enter') return session.run('slide.new')
      if (event.key === 'Delete' || event.key === 'Backspace') return session.run('slide.delete', { ids })
      if (event.key === 'd' && mod) return session.run('slide.duplicate')
      if ((event.key === 'z' || event.key === 'y') && mod) return session.run(event.key === 'z' && !event.shiftKey ? 'edit.undo' : 'edit.redo')
      return false
    }
    if (done() !== false) event.preventDefault()
  }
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
  const [menu, setMenu] = useState<{ x: number; y: number; section: number | null } | null>(null)
  const { over, start, move, end } = useDragging(model)
  const { put, paste } = useClipboard(session, readOnly, true)
  const { folded, toggle, rows } = useFolds(view.slides)
  useEffect(() => void list.current?.querySelector(`[data-slide="${view.slide}"]`)?.scrollIntoView({ block: 'nearest', inline: 'nearest' }), [view.slide, grid])
  const context = (event: MouseEvent, index: number | null, section: number | null) => {
    event.preventDefault()
    if (index !== null && !view.picked.includes(view.slides[index]?.id ?? 0)) pick(model, index, { shiftKey: false, ctrlKey: false, metaKey: false })
    setMenu({ x: event.clientX, y: event.clientY, section })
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
              onClick={(event) => pick(model, index, event)}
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
      {menu ? <SlideMenu model={model} at={menu} section={menu.section} onClose={() => setMenu(null)} /> : null}
    </div>
  )
}
