import { useEffect, useMemo, useRef, useState } from 'react'
import { CaseSensitive, ChevronDown, ChevronUp, Replace, X } from 'lucide-react'
import { Button, Input, ToolbarButton } from '@acloud/plugin-sdk'

type Props = {
  source: string
  canEdit: boolean
  onSelect: (start: number, end: number) => void
  onReplace: (nextSource: string, cursor: number) => void
  onClose: () => void
}

export function FindBar({ source, canEdit, onSelect, onReplace, onClose }: Props) {
  const [query, setQuery] = useState('')
  const [replacement, setReplacement] = useState('')
  const [matchCase, setMatchCase] = useState(false)
  const [showReplace, setShowReplace] = useState(false)
  const [index, setIndex] = useState(0)
  const queryRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    queryRef.current?.focus()
    queryRef.current?.select()
  }, [])

  const matches = useMemo(() => {
    if (!query) return [] as number[]
    const hay = matchCase ? source : source.toLowerCase()
    const needle = matchCase ? query : query.toLowerCase()
    const found: number[] = []
    let pos = 0
    while (pos <= hay.length - needle.length) {
      const at = hay.indexOf(needle, pos)
      if (at === -1) break
      found.push(at)
      pos = at + Math.max(1, needle.length)
    }
    return found
  }, [source, query, matchCase])

  const safeIndex = matches.length ? index % matches.length : 0

  const step = (delta: number) => {
    if (!matches.length) return
    const next = (safeIndex + delta + matches.length) % matches.length
    setIndex(next)
    onSelect(matches[next], matches[next] + query.length)
  }

  const replaceCurrent = () => {
    if (!canEdit || !matches.length) return
    const start = matches[safeIndex]
    const next = source.slice(0, start) + replacement + source.slice(start + query.length)
    onReplace(next, start + replacement.length)
  }

  const replaceAll = () => {
    if (!canEdit || !matches.length) return
    let out = ''
    let prev = 0
    for (const start of matches) {
      out += source.slice(prev, start) + replacement
      prev = start + query.length
    }
    out += source.slice(prev)
    onReplace(out, Math.min(out.length, matches[0] + replacement.length))
  }

  return <div className="find-bar" role="search" aria-label="Find and replace">
    <div className="find-row">
      <Input
        ref={queryRef}
        aria-label="Find in file"
        placeholder="Find in file…"
        value={query}
        onChange={event => {
          setQuery(event.target.value)
          setIndex(0)
        }}
        onKeyDown={event => {
          if (event.key === 'Enter') {
            event.preventDefault()
            step(event.shiftKey ? -1 : 1)
          } else if (event.key === 'Escape') {
            event.preventDefault()
            onClose()
          }
        }}
      />
      <span className="find-count">
        {query ? (matches.length ? `${safeIndex + 1} / ${matches.length}` : '0 results') : ''}
      </span>
      <ToolbarButton icon={CaseSensitive} label="Match case" pressed={matchCase} onClick={() => setMatchCase(v => !v)} />
      <ToolbarButton icon={ChevronUp} label="Previous match" disabled={!matches.length} onClick={() => step(-1)} />
      <ToolbarButton icon={ChevronDown} label="Next match" disabled={!matches.length} onClick={() => step(1)} />
      {canEdit && <ToolbarButton icon={Replace} label="Toggle replace" pressed={showReplace} onClick={() => setShowReplace(v => !v)} />}
      <ToolbarButton icon={X} label="Close find" onClick={onClose} />
    </div>
    {showReplace && canEdit && <div className="find-row">
      <Input
        aria-label="Replace with"
        placeholder="Replace with…"
        value={replacement}
        onChange={event => setReplacement(event.target.value)}
        onKeyDown={event => {
          if (event.key === 'Enter') {
            event.preventDefault()
            replaceCurrent()
          } else if (event.key === 'Escape') {
            event.preventDefault()
            onClose()
          }
        }}
      />
      <Button variant="outlined" compact disabled={!matches.length} onClick={replaceCurrent}>Replace</Button>
      <Button variant="outlined" compact disabled={!matches.length} onClick={replaceAll}>All</Button>
    </div>}
  </div>
}
