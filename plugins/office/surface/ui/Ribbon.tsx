import { ChevronDown, ChevronUp, SquareArrowOutDownRight } from 'lucide-react'
import { useLayoutEffect, useRef, useState, type KeyboardEvent, type ReactNode } from 'react'
import { useWords } from '../core/words.ts'
import { ControlView, useHost } from './Control.tsx'
import { Ends } from './Ends.tsx'
import { Popup } from './Popup.tsx'
import type { Block, Group, Tab } from './ribbon.ts'
import { NARROW } from './tabs.ts'

function BlockView({ block }: { block: Block }) {
  if ('big' in block) return <ControlView control={block.big} size="big" />
  if ('wide' in block) return <div className="wide"><ControlView control={block.wide} size="labelled" /></div>
  if ('stack' in block) {
    return (
      <div className={block.stack.every((control) => control.kind !== 'own') ? 'stack bare' : 'stack'}>
        {block.stack.map((control, index) => (
          <ControlView key={index} control={control} size="labelled" />
        ))}
      </div>
    )
  }
  return (
    <div className="rows">
      {block.rows.map((row, index) => (
        <div key={index}>
          {row.map((control, at) => (
            <ControlView key={at} control={control} size="small" />
          ))}
        </div>
      ))}
    </div>
  )
}

function GroupBody({ group }: { group: Group }) {
  const host = useHost()
  const say = useWords()
  return (
    <>
      <div className="blocks">
        {group.blocks.map((block, index) => (
          <BlockView key={index} block={block} />
        ))}
      </div>
      <footer>
        <span>{say(group.words)}</span>
        {group.dialog ? (
          <button type="button" title={say(group.dialog.words)} aria-label={say(group.dialog.words)} onClick={() => group.dialog && host.run(group.dialog)}>
            <SquareArrowOutDownRight size={10} aria-hidden />
          </button>
        ) : null}
      </footer>
    </>
  )
}

function Folded({ group }: { group: Group }) {
  const say = useWords()
  const [open, setOpen] = useState(false)
  const anchor = useRef<HTMLButtonElement>(null)
  return (
    <section className="group folded" aria-label={say(group.words)}>
      <button ref={anchor} type="button" className="control big" aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>
        <group.icon size={26} strokeWidth={1.5} aria-hidden />
        <span>{say(group.words)}</span>
        <ChevronDown className="arrow" size={10} aria-hidden />
      </button>
      {open ? (
        <Popup anchor={anchor} label={say(group.words)} role="dialog" onClose={() => setOpen(false)}>
          <section className="group">
            <GroupBody group={group} />
          </section>
        </Popup>
      ) : null}
    </section>
  )
}

type Step = 'tight' | 'folded'
type Widths = { full: number; tight: number }

const FOLDED_WIDTH = 108
const ICON_WIDTH = 28
const MOST_OVER = 600

function widthsOf(section: HTMLElement): Widths {
  const full = section.offsetWidth
  const labels = [...section.querySelectorAll<HTMLElement>('.stack.bare')].reduce((sum, stack) => sum + Math.max(0, stack.offsetWidth - Math.max(...[...stack.children].map((row) => (row.classList.contains('split') ? ICON_WIDTH + 14 : ICON_WIDTH)))), 0)
  return { full, tight: full - labels }
}

function stepsFor(groups: readonly Group[], room: number, widthOf: (group: Group) => Widths): ReadonlyMap<string, Step> {
  const steps = new Map<string, Step>()
  let missing = groups.reduce((sum, group) => sum + widthOf(group).full, 0) - room
  const shrink = (step: Step, saved: (widths: Widths) => number) => {
    for (const group of [...groups].reverse()) {
      if (missing <= 0) return
      const by = saved(widthOf(group))
      if (by <= 0) continue
      steps.set(group.key, step)
      missing -= by
    }
  }
  shrink('tight', ({ full, tight }) => full - tight)
  shrink('folded', ({ tight }) => tight - FOLDED_WIDTH)
  return steps
}

function useFolding(tab: Tab) {
  const area = useRef<HTMLDivElement>(null)
  const widths = useRef(new Map<string, Widths>())
  const over = useRef(0)
  const shown = useRef(tab.key)
  const again = useRef<() => void>(() => {})
  const current = useRef<ReadonlyMap<string, Step>>(new Map())
  const [steps, setSteps] = useState<ReadonlyMap<string, Step>>(new Map())
  useLayoutEffect(() => {
    const element = area.current
    if (!element) return
    const fit = () => {
      if (innerWidth <= NARROW) return setSteps((current.current = new Map())), true
      for (const child of element.querySelectorAll<HTMLElement>('[data-group]:not(.tight)')) widths.current.set(`${tab.key}:${child.dataset.group}`, widthsOf(child))
      const next = stepsFor(tab.groups, element.clientWidth - 16 - over.current, (group) => widths.current.get(`${tab.key}:${group.key}`) ?? { full: 0, tight: 0 })
      const changes = [...current.current].join() !== [...next].join()
      if (changes) setSteps((current.current = next))
      return changes
    }
    const settle = () => {
      const missing = innerWidth > NARROW ? element.scrollWidth - element.clientWidth : 0
      if (missing <= 0) return
      do over.current += missing
      while (over.current < MOST_OVER && !fit())
    }
    const afresh = () => {
      over.current = 0
      if (!fit()) settle()
    }
    again.current = settle
    if (shown.current === tab.key) fit()
    else afresh()
    shown.current = tab.key
    const watch = new ResizeObserver(afresh)
    watch.observe(element)
    return () => watch.disconnect()
  }, [tab])
  useLayoutEffect(() => again.current(), [steps, tab])
  return { area, steps }
}

function Panel({ tab }: { tab: Tab }) {
  const say = useWords()
  const { area, steps } = useFolding(tab)
  return (
    <div className="panel-area">
      <div className="panel" ref={area} role="tabpanel" id="ribbon-panel" aria-label={say(tab.words)}>
        {tab.groups.map((group) =>
          steps.get(group.key) === 'folded' ? (
            <Folded key={group.key} group={group} />
          ) : (
            <section key={group.key} className={steps.has(group.key) ? 'group tight' : 'group'} data-group={group.key} aria-label={say(group.words)}>
              <GroupBody group={group} />
            </section>
          ),
        )}
      </div>
      <Ends key={tab.key} area={area} watched={steps} />
    </div>
  )
}

function stepTabs(event: KeyboardEvent<HTMLElement>): void {
  const tabs = [...event.currentTarget.querySelectorAll<HTMLElement>('[role=tab]')]
  const at = tabs.indexOf(document.activeElement as HTMLElement)
  const to = { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: tabs.length - 1 }[event.key]
  if (to === undefined || at < 0) return
  event.preventDefault()
  const next = tabs[(to + tabs.length) % tabs.length]
  next?.focus()
  next?.click()
}

type Props = { tabs: readonly Tab[]; current: string; onChoose: (key: string) => void; open: boolean; onFold: (open: boolean) => void; onFile: () => void; end?: ReactNode }

export function Ribbon({ tabs, current, onChoose, open, onFold, onFile, end }: Props) {
  const say = useWords()
  const tab = tabs.find(({ key }) => key === current) ?? tabs[0]
  if (!tab) return null
  return (
    <section className="ribbon" aria-label={say(['Ribbon', 'Menüband'])}>
      <div className="tabs">
        <button type="button" className="file" onClick={onFile}>
          {say(['File', 'Datei'])}
        </button>
        <div role="tablist" aria-label={say(['Tabs of the ribbon', 'Registerkarten des Menübands'])} onKeyDown={stepTabs}>
          {tabs.map((item) => (
            <button
              key={item.key}
              type="button"
              role="tab"
              className={item.context ? 'context' : undefined}
              aria-selected={item === tab}
              aria-controls={open && item === tab ? 'ribbon-panel' : undefined}
              tabIndex={item === tab ? 0 : -1}
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => {
                onChoose(item.key)
                if (innerWidth <= NARROW) onFold(!open || item !== tab)
                else if (!open) onFold(true)
              }}
              onDoubleClick={() => onFold(!open)}
            >
              {say(item.words)}
            </button>
          ))}
        </div>
        {end}
        <button type="button" className="fold" onMouseDown={(event) => event.preventDefault()} aria-expanded={open} title={say(['Show or hide the ribbon', 'Menüband ein- oder ausblenden'])} aria-label={say(['Show or hide the ribbon', 'Menüband ein- oder ausblenden'])} onClick={() => onFold(!open)}>
          {open ? <ChevronUp size={14} aria-hidden /> : <ChevronDown size={14} aria-hidden />}
        </button>
      </div>
      {open ? <Panel key={tab.key} tab={tab} /> : null}
    </section>
  )
}
