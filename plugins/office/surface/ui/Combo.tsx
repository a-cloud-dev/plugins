import { ChevronDown } from 'lucide-react'
import { useEffect, useId, useRef, useState, type CSSProperties, type KeyboardEvent } from 'react'
import { useFollowed } from '../core/followed.ts'
import { useWords, type Words } from '../core/words.ts'
import { Popup } from './Popup.tsx'

type Option = { value: string; label: string; style?: CSSProperties }
type Props = { words: Words; value: string; options: readonly Option[]; width: number; onChoose: (value: string) => void; free?: (text: string) => boolean; disabled?: boolean }

export function Combo({ words, value, options, width, onChoose, free, disabled }: Props) {
  const say = useWords()
  const list = useId()
  const anchor = useRef<HTMLInputElement>(null)
  const [writing, setWriting] = useState(false)
  const [text, setHeld] = useFollowed(value, value, writing)
  const setText = (next: string) => (setWriting(false), setHeld(next))
  const [open, setOpen] = useState(false)
  const [at, setAt] = useState(-1)
  const choose = (chosen: string) => {
    setOpen(false)
    setText(chosen)
    onChoose(chosen)
  }
  const commit = () => {
    const known = options.find((option) => option.label.toLowerCase() === text.trim().toLowerCase())
    if (known) choose(known.value)
    else if (free?.(text.trim())) choose(text.trim())
    else setText(value)
  }
  const onKeyDown = (event: KeyboardEvent) => {
    event.stopPropagation()
    if (event.key === 'Escape') {
      setText(value)
      setOpen(false)
    } else if (event.key === 'Enter') {
      event.preventDefault()
      const marked = open && at >= 0 ? options[at] : undefined
      if (marked) choose(marked.value)
      else commit()
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      event.preventDefault()
      setOpen(true)
      setAt((held) => Math.min(options.length - 1, Math.max(0, held + (event.key === 'ArrowDown' ? 1 : -1))))
    }
  }
  const typed = (next: string) => {
    setWriting(true)
    setHeld(next)
    setAt(options.findIndex((option) => next !== '' && option.label.toLowerCase().startsWith(next.toLowerCase())))
  }
  return (
    <span className="combo" style={{ width }}>
      <input
        ref={anchor}
        role="combobox"
        aria-label={say(words)}
        title={say(words)}
        aria-expanded={open}
        aria-controls={list}
        aria-activedescendant={open && at >= 0 ? `${list}-${at}` : undefined}
        value={text}
        disabled={disabled}
        spellCheck={false}
        onFocus={(event) => (setWriting(true), event.currentTarget.select())}
        onChange={(event) => typed(event.currentTarget.value)}
        onBlur={() => (open ? setWriting(false) : setText(value))}
        onKeyDown={onKeyDown}
      />
      <button type="button" tabIndex={-1} aria-hidden disabled={disabled} onClick={() => setOpen(!open)}>
        <ChevronDown size={12} />
      </button>
      {open ? <Options id={list} anchor={anchor} options={options} at={at} value={value} label={say(words)} onChoose={choose} onClose={() => (setOpen(false), document.activeElement !== anchor.current && setText(value))} /> : null}
    </span>
  )
}

type ListProps = { id: string; anchor: { current: HTMLElement | null }; options: readonly Option[]; at: number; value: string; label: string; onChoose: (value: string) => void; onClose: () => void }

function Options({ id, anchor, options, at, value, label, onChoose, onClose }: ListProps) {
  const box = useRef<HTMLDivElement>(null)
  useEffect(() => {
    const shown = at >= 0 ? at : options.findIndex((option) => option.value === value)
    box.current?.children[shown]?.scrollIntoView({ block: 'nearest' })
  }, [at, options, value])
  return (
    <Popup anchor={anchor} label={label} role="listbox" focus={false} onClose={onClose}>
      <div ref={box}>
        {options.map((option, index) => (
          <button key={option.value} id={`${id}-${index}`} type="button" role="option" tabIndex={-1} className={index === at ? 'entry at' : 'entry'} aria-selected={option.value === value} style={option.style} onPointerDown={(event) => event.preventDefault()} onClick={() => onChoose(option.value)}>
            <span>{option.label}</span>
          </button>
        ))}
      </div>
    </Popup>
  )
}
