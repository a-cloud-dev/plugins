import { useEffect, useRef, useState, type ClipboardEvent, type KeyboardEvent } from 'react'
import { BoldIcon, ItalicIcon, LinkIcon, ListIcon, ListOrderedIcon, RemoveFormattingIcon, UnderlineIcon } from 'lucide-react'
import { Button } from '@/ui/Button'
import { InlineInput } from '@/ui/kit'
import { ToolbarButton } from '@/ui/kit/ToolbarButton'
import type { CalendarMessageKey } from '../messages'
import { useEnv } from '../state/env'
import { cleanHtml, htmlOfPlain, isFormatted, plainOf } from './rich'

export type Text = { description: string; rich: string | null }
type Props = Text & { label: string; placeholder: string; onChange: (text: Text) => void }

const TOOLS = [
  ['bold', 'cal.text.bold', BoldIcon, 'mod+b'],
  ['italic', 'cal.text.italic', ItalicIcon, 'mod+i'],
  ['underline', 'cal.text.underline', UnderlineIcon, 'mod+u'],
  ['insertUnorderedList', 'cal.text.bullets', ListIcon, undefined],
  ['insertOrderedList', 'cal.text.numbers', ListOrderedIcon, undefined],
] as const satisfies ReadonlyArray<readonly [string, CalendarMessageKey, typeof BoldIcon, string | undefined]>

const run = (command: string, value?: string) => document.execCommand(command, false, value)

function LinkRow({ onDone }: { onDone: (address: string | null) => void }) {
  const { t } = useEnv()
  const [address, setAddress] = useState('')
  const done = () => {
    const text = address.trim()
    onDone(text === '' ? null : /^(?:https?:\/\/|mailto:)/i.test(text) ? text : text.includes('@') && !text.includes('/') ? `mailto:${text}` : `https://${text}`)
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' && event.key !== 'Escape') return
    event.preventDefault()
    event.stopPropagation()
    if (event.key === 'Enter') done()
    else onDone(null)
  }
  return (
    <div className="flex items-center gap-2 px-2 pb-1" onKeyDown={onKeyDown}>
      <InlineInput autoFocus width="100%" label={t('cal.text.address')} placeholder={t('cal.text.address')} value={address} onChange={(event) => setAddress(event.target.value)} />
      <Button compact onClick={done}>{t('cal.text.apply')}</Button>
    </div>
  )
}

function useSelectionKeeper() {
  const box = useRef<HTMLDivElement>(null)
  const range = useRef<Range | null>(null)
  const keep = () => {
    const selection = document.getSelection()
    const held = selection?.rangeCount ? selection.getRangeAt(0) : null
    range.current = held && box.current?.contains(held.commonAncestorContainer) ? held.cloneRange() : null
  }
  const giveBack = () => {
    box.current?.focus()
    if (!range.current) return
    const selection = document.getSelection()
    selection?.removeAllRanges()
    selection?.addRange(range.current)
  }
  return { box, keep, giveBack }
}

export function RichEditor({ description, rich, label, placeholder, onChange }: Props) {
  const { t } = useEnv()
  const { box, keep, giveBack } = useSelectionKeeper()
  const [isLinking, setLinking] = useState(false)
  const [first] = useState(() => rich ?? htmlOfPlain(description))
  useEffect(() => {
    if (box.current) box.current.innerHTML = cleanHtml(first)
  }, [box, first])
  const tell = () => {
    const html = cleanHtml(box.current?.innerHTML ?? '')
    onChange({ description: plainOf(html), rich: isFormatted(html) ? html : null })
  }
  const paste = (event: ClipboardEvent) => {
    event.preventDefault()
    const html = event.clipboardData.getData('text/html')
    run('insertHTML', html ? cleanHtml(html) : htmlOfPlain(event.clipboardData.getData('text/plain')))
  }
  const askLink = () => {
    keep()
    setLinking(true)
  }
  const link = (address: string | null) => {
    setLinking(false)
    giveBack()
    if (!address) return
    if (document.getSelection()?.isCollapsed) run('insertHTML', cleanHtml(`<a href="${htmlOfPlain(address)}">${htmlOfPlain(address)}</a>`))
    else run('createLink', address)
    tell()
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== 'k') return
    event.preventDefault()
    askLink()
  }
  return (
    <div className="w-full rounded-md border border-border focus-within:border-ring">
      <div role="toolbar" aria-label={t('cal.text.format')} className="flex flex-wrap items-center gap-0.5 p-1" onMouseDown={(event) => event.preventDefault()}>
        {TOOLS.map(([command, name, icon, shortcut]) => <ToolbarButton key={command} icon={icon} label={t(name)} shortcut={shortcut} onClick={() => { box.current?.focus(); run(command); tell() }} />)}
        <ToolbarButton icon={LinkIcon} label={t('cal.text.link')} shortcut="mod+k" onClick={askLink} />
        <ToolbarButton icon={RemoveFormattingIcon} label={t('cal.text.clear')} onClick={() => { run('removeFormat'); run('unlink'); tell() }} />
      </div>
      {isLinking ? <LinkRow onDone={link} /> : null}
      <div className="relative">
        {description === '' && rich === null ? <span aria-hidden className="pointer-events-none absolute top-1 left-2 text-sm text-subtle">{placeholder}</span> : null}
        <div ref={box} role="textbox" aria-multiline aria-label={label} contentEditable suppressContentEditableWarning tabIndex={0} onInput={tell} onPaste={paste} onKeyDown={onKeyDown} className="max-h-60 min-h-20 overflow-y-auto px-2 py-1 text-sm break-words outline-none [&_a]:text-primary [&_a]:underline [&_ol]:list-decimal [&_ol]:pl-5 [&_ul]:list-disc [&_ul]:pl-5" />
      </div>
    </div>
  )
}
