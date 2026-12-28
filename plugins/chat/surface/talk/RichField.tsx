import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type RefObject } from 'react'
import { drawn, rowsOf } from './drawing.ts'
import { caretToEnd, closesSign, format, formatsHere, paste, startsRow, withoutStyle, type Format } from './editor.ts'
import { written } from './written.ts'

type Props = {
  field: RefObject<HTMLDivElement | null>
  value: string
  label: string
  placeholder?: string
  offered?: { count: number; at: number }
  autoFocus?: boolean
  onText: (text: string) => void
  onFormats?: (formats: Format[]) => void
  onMarked?: (isMarked: boolean) => void
  onFiles?: (files: FileList) => void
  onKeyDown: (event: KeyboardEvent) => void
}

const KEYS: Record<string, Format> = { b: 'bold', i: 'italic', e: 'code' }
const SIGN = /[*_~`]/

function useFormats(field: Props['field'], onFormats: Props['onFormats']) {
  useEffect(() => {
    if (!onFormats) return
    const told = () => {
      if (field.current?.contains(document.activeElement)) onFormats(formatsHere())
    }
    document.addEventListener('selectionchange', told)
    return () => document.removeEventListener('selectionchange', told)
  }, [])
}

function useMarked(field: Props['field'], onMarked: Props['onMarked']) {
  useEffect(() => {
    if (!onMarked) return
    const told = () => {
      const selection = getSelection()
      onMarked(selection !== null && !selection.isCollapsed && field.current?.contains(selection.anchorNode) === true)
    }
    const released = () => setTimeout(told)
    const emptied = () => (getSelection()?.isCollapsed === false ? undefined : told())
    document.addEventListener('pointerup', released)
    document.addEventListener('keyup', told)
    document.addEventListener('selectionchange', emptied)
    return () => {
      document.removeEventListener('pointerup', released)
      document.removeEventListener('keyup', told)
      document.removeEventListener('selectionchange', emptied)
    }
  }, [])
}

const isEmpty = (node: HTMLElement): boolean => node.textContent?.replace(/\u200b/g, '') === '' && node.querySelector('li, blockquote, pre') === null

export function RichField({ field, value, label, placeholder, offered, autoFocus, onText, onFormats, onMarked, onFiles, onKeyDown }: Props) {
  const known = useRef('')
  const [isBlank, setBlank] = useState(value === '')
  const look = (node: HTMLElement) => setBlank(isEmpty(node))
  useFormats(field, onFormats)
  useMarked(field, onMarked)
  useLayoutEffect(() => {
    const node = field.current
    if (!node || value === known.current) return
    known.current = value
    node.replaceChildren(...drawn(value))
    look(node)
    if (document.activeElement === node) caretToEnd(node)
  }, [value])
  useEffect(() => {
    document.execCommand('defaultParagraphSeparator', false, 'div')
    const node = field.current
    if (!node || !autoFocus) return
    node.focus()
    caretToEnd(node)
  }, [])
  const read = (typed: string | null) => {
    const node = field.current
    if (!node) return
    if (typed !== null && SIGN.test(typed)) closesSign(node)
    known.current = written(rowsOf(node))
    if (typed === null && isEmpty(node)) withoutStyle()
    look(node)
    onFormats?.(formatsHere())
    onText(known.current)
  }
  const take = (event: { preventDefault: () => void }, data: DataTransfer) => {
    event.preventDefault()
    if (data.files.length > 0) onFiles?.(data.files)
    else paste(data.getData('text/plain').replace(/\r\n?/g, '\n'))
  }
  const pressed = (event: KeyboardEvent) => {
    const node = field.current
    if (!node || event.nativeEvent.isComposing) return
    const hasMod = (event.ctrlKey || event.metaKey) && !event.altKey && !event.shiftKey
    const wanted = KEYS[event.key.toLowerCase()]
    if (hasMod && (wanted !== undefined || event.key.toLowerCase() === 'u')) {
      event.preventDefault()
      if (wanted !== undefined) format(wanted)
      onFormats?.(formatsHere())
    } else if (event.key === ' ' && startsRow(node)) event.preventDefault()
    else onKeyDown(event)
  }
  return (
    <div
      ref={field}
      className={`rich words${isBlank ? ' blank' : ''}`}
      contentEditable
      suppressContentEditableWarning
      role="textbox"
      aria-multiline="true"
      aria-label={label}
      aria-autocomplete={offered ? 'list' : undefined}
      aria-controls={offered && offered.count > 0 ? 'offered' : undefined}
      aria-activedescendant={offered && offered.count > 0 ? `offered-${offered.at}` : undefined}
      data-placeholder={placeholder}
      onInput={(event) => read((event.nativeEvent as InputEvent).data ?? null)}
      onKeyDown={pressed}
      onPaste={(event) => take(event, event.clipboardData)}
      onDrop={(event) => event.dataTransfer.files.length === 0 && take(event, event.dataTransfer)}
    />
  )
}
