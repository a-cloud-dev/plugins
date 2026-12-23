import { ChevronDown } from 'lucide-react'
import { createContext, Fragment, use, useRef, useState, type RefObject } from 'react'
import { LocaleContext, shownKeys, useWords, type Words } from '../core/words.ts'
import { Popup } from './Popup.tsx'
import type { Action, Control, Entry, Host } from './ribbon.ts'

export const HostContext = createContext<Host | null>(null)

export function useHost(): Host {
  const host = use(HostContext)
  if (!host) throw new Error('used outside the frame')
  return host
}

export function useHint(): (id: string, words: Words) => string {
  const host = useHost()
  const say = useWords()
  const locale = use(LocaleContext)
  return (id, words) => {
    const keys = host.keys(id)
    return keys ? `${say(words)} (${shownKeys(keys, locale)})` : say(words)
  }
}

type Size = 'big' | 'labelled' | 'small'

function Face({ action, size }: { action: Action; size: Size }) {
  const say = useWords()
  const Icon = action.icon
  return (
    <>
      {action.picture ?? (Icon ? <Icon size={size === 'big' ? 26 : 16} strokeWidth={size === 'big' ? 1.5 : 1.75} aria-hidden /> : null)}
      {size === 'small' ? null : <span>{say(action.words)}</span>}
    </>
  )
}

export function Entries({ items, close }: { items: readonly Entry[]; close: () => void }) {
  const host = useHost()
  const say = useWords()
  const locale = use(LocaleContext)
  return items.map((item, index) => {
    if ('line' in item) return <hr key={index} />
    if ('heading' in item) return <h4 key={index}>{say(item.heading)}</h4>
    if ('draw' in item) return <Fragment key={item.key}>{item.draw(close)}</Fragment>
    const on = item.on?.()
    const keys = item.params ? null : host.keys(item.id)
    return (
      <button
        key={index}
        type="button"
        className="entry"
        role={on === undefined ? 'menuitem' : 'menuitemcheckbox'}
        aria-checked={on}
        disabled={host.off(item.id)}
        onClick={() => {
          close()
          host.run(item)
        }}
      >
        <i>{item.picture ?? (item.icon ? <item.icon size={16} strokeWidth={1.75} aria-hidden /> : null)}</i>
        <span>{say(item.words)}</span>
        {keys ? <kbd>{shownKeys(keys, locale)}</kbd> : null}
      </button>
    )
  })
}

export function EntryMenu({ anchor, words, items, onClose }: { anchor: RefObject<HTMLElement | null>; words: Words; items: readonly Entry[]; onClose: () => void }) {
  const say = useWords()
  return (
    <Popup anchor={anchor} label={say(words)} onClose={onClose}>
      <Entries items={items} close={onClose} />
    </Popup>
  )
}

function MenuButton({ control, size }: { control: Extract<Control, { kind: 'menu' }>; size: Size }) {
  const host = useHost()
  const say = useWords()
  const hint = useHint()
  const [open, setOpen] = useState(false)
  const anchor = useRef<HTMLButtonElement>(null)
  const off = control.id !== '' && host.off(control.id)
  const opener = { ref: anchor, 'aria-haspopup': 'menu' as const, 'aria-expanded': open, onClick: () => setOpen(!open) }
  const arrow = <ChevronDown className="arrow" size={10} strokeWidth={2} aria-hidden />
  const menu = open ? <EntryMenu anchor={anchor} words={control.words} items={control.items} onClose={() => setOpen(false)} /> : null
  if (!control.main) {
    return (
      <>
        <button type="button" {...opener} className={`control ${size}`} title={hint(control.id, control.words)} aria-label={say(control.words)} disabled={off}>
          <Face action={control} size={size} />
          {arrow}
        </button>
        {menu}
      </>
    )
  }
  return (
    <span className={`split ${size}`}>
      <button type="button" className={`control ${size}`} title={hint(control.id, control.words)} aria-label={say(control.words)} aria-pressed={control.on?.()} disabled={off} onClick={() => host.run(control)}>
        <Face action={control} size={size} />
      </button>
      <button type="button" {...opener} className="opener" aria-label={say([`More: ${control.words[0]}`, `Mehr: ${control.words[1]}`])} disabled={off}>
        {arrow}
      </button>
      {menu}
    </span>
  )
}

export function ControlView({ control, size }: { control: Control; size: Size }) {
  const host = useHost()
  const say = useWords()
  const hint = useHint()
  if (control.kind === 'own') return control.draw()
  if (control.kind === 'menu') return <MenuButton control={control} size={size} />
  return (
    <button type="button" className={`control ${size}`} title={hint(control.id, control.words)} aria-label={say(control.words)} aria-pressed={control.on?.()} disabled={host.off(control.id)} onClick={() => host.run(control)}>
      <Face action={control} size={size} />
    </button>
  )
}
