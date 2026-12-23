import { ChevronDown, ChevronUp, SquareArrowOutDownRight } from 'lucide-react'
import { useLayoutEffect, useRef, useState, type KeyboardEvent } from 'react'
import { useWords } from '../core/words.ts'
import { ControlView, useHost } from './Control.tsx'
import { Popup } from './Popup.tsx'
import type { Block, Group, Tab } from './ribbon.ts'
import { NARROW } from './tabs.ts'

function BlockView({ block }: { block: Block }) {
  if ('big' in block) return <ControlView control={block.big} size="big" />
  if ('wide' in block) return <div className="wide"><ControlView control={block.wide} size="labelled" /></div>
  if ('stack' in block) {
    return (
      <div className="stack">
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
          <div className="group">
            <GroupBody group={group} />
          </div>
        </Popup>
      ) : null}
    </section>
  )
}

function useFolding(tab: Tab) {
  const area = useRef<HTMLDivElement>(null)
  const widths = useRef(new Map<string, number>())
  const [folded, setFolded] = useState<ReadonlySet<string>>(new Set())
  useLayoutEffect(() => {
    const element = area.current
    if (!element) return
    const fit = () => {
      if (innerWidth <= NARROW) return setFolded(new Set())
      for (const child of element.querySelectorAll<HTMLElement>('[data-group]:not(.folded)')) widths.current.set(`${tab.key}:${child.dataset.group}`, child.offsetWidth)
      const wide = (group: Group) => widths.current.get(`${tab.key}:${group.key}`) ?? 0
      let missing = tab.groups.reduce((sum, group) => sum + wide(group), 0) - element.clientWidth + 16
      const next = new Set<string>()
      for (const group of [...tab.groups].reverse()) {
        if (missing <= 0) break
        if (wide(group) <= FOLDED_WIDTH) continue
        next.add(group.key)
        missing -= wide(group) - FOLDED_WIDTH
      }
      setFolded((held) => ([...held].join() === [...next].join() ? held : next))
    }
    fit()
    const watch = new ResizeObserver(fit)
    watch.observe(element)
    return () => watch.disconnect()
  }, [tab])
  return { area, folded }
}

const FOLDED_WIDTH = 108

function Panel({ tab }: { tab: Tab }) {
  const say = useWords()
  const { area, folded } = useFolding(tab)
  return (
    <div className="panel" ref={area} role="tabpanel" id="ribbon-panel" aria-label={say(tab.words)}>
      {tab.groups.map((group) =>
        folded.has(group.key) ? (
          <Folded key={group.key} group={group} />
        ) : (
          <section key={group.key} className="group" data-group={group.key} aria-label={say(group.words)}>
            <GroupBody group={group} />
          </section>
        ),
      )}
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

type Props = { tabs: readonly Tab[]; current: string; onChoose: (key: string) => void; open: boolean; onFold: (open: boolean) => void; onFile: () => void }

export function Ribbon({ tabs, current, onChoose, open, onFold, onFile }: Props) {
  const say = useWords()
  const tab = tabs.find(({ key }) => key === current) ?? tabs[0]
  if (!tab) return null
  return (
    <div className="ribbon">
      <nav role="tablist" aria-label={say(['Ribbon', 'Menüband'])} onKeyDown={stepTabs}>
        <button type="button" className="file" onClick={onFile}>
          {say(['File', 'Datei'])}
        </button>
        {tabs.map((item) => (
          <button
            key={item.key}
            type="button"
            role="tab"
            className={item.context ? 'context' : undefined}
            aria-selected={item === tab}
            aria-controls="ribbon-panel"
            tabIndex={item === tab ? 0 : -1}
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
        <button type="button" className="fold" aria-expanded={open} title={say(['Show or hide the ribbon', 'Menüband ein- oder ausblenden'])} aria-label={say(['Show or hide the ribbon', 'Menüband ein- oder ausblenden'])} onClick={() => onFold(!open)}>
          {open ? <ChevronUp size={14} aria-hidden /> : <ChevronDown size={14} aria-hidden />}
        </button>
      </nav>
      {open ? <Panel key={tab.key} tab={tab} /> : null}
    </div>
  )
}
