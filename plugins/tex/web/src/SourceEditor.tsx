import { useMemo, useRef, type KeyboardEvent, type RefObject } from 'react'
import { Textarea } from '@acloud/plugin-sdk'
import type { LogIssue } from './logParser'

const STRUCTURE_CMD = /^\\(?:part|chapter|section|subsection|subsubsection|paragraph|documentclass|usepackage|begin|end)\*?$/
const REF_CMD = /^\\(?:input|include|cite|ref|eqref|label|bibliography|bibliographystyle)\*?$/

function highlight(source: string) {
  return source
    .split(/(%[^\n]*|\\[a-zA-Z]+\*?|\\[^a-zA-Z\n]|\$[^$\n]*\$|[{}\[\]])/g)
    .map((token, index) => {
      let kind = ''
      if (token.startsWith('%')) kind = 'comment'
      else if (STRUCTURE_CMD.test(token)) kind = 'structure'
      else if (REF_CMD.test(token)) kind = 'ref'
      else if (token.startsWith('\\')) kind = 'command'
      else if (token.startsWith('$')) kind = 'math'
      else if (/^[{}\[\]]$/.test(token)) kind = 'brace'
      return kind ? <span className={'syntax-' + kind} key={index}>{token}</span> : token
    })
}

export function SourceEditor({
  source,
  canEdit,
  input,
  activeLine,
  issues,
  onChange,
  onPosition,
  onShortcut,
}: {
  source: string
  canEdit: boolean
  input: RefObject<HTMLTextAreaElement | null>
  activeLine: number
  issues: LogIssue[]
  onChange: (value: string) => void
  onPosition: (offset: number, line: number, column: number) => void
  onShortcut?: (action: 'bold' | 'italic' | 'math' | 'find') => void
}) {
  const painted = useRef<HTMLPreElement>(null)
  const numbers = useRef<HTMLDivElement>(null)
  const tokens = useMemo(() => highlight(source), [source])
  const lineCount = useMemo(() => source.split('\n').length, [source])

  const issueByLine = useMemo(() => {
    const map = new Map<number, LogIssue>()
    for (const issue of issues) {
      if (!issue.line) continue
      const existing = map.get(issue.line)
      if (!existing || (existing.severity === 'warning' && issue.severity === 'error')) {
        map.set(issue.line, issue)
      }
    }
    return map
  }, [issues])

  const sync = () => {
    if (!input.current) return
    if (painted.current) {
      painted.current.scrollTop = input.current.scrollTop
      painted.current.scrollLeft = input.current.scrollLeft
    }
    if (numbers.current) numbers.current.scrollTop = input.current.scrollTop
  }

  const position = () => {
    if (!input.current) return
    const offset = input.current.selectionStart
    const before = input.current.value.slice(0, offset)
    const lines = before.split('\n')
    onPosition(offset, lines.length, lines[lines.length - 1].length + 1)
  }

  const onKeyDown = (event: KeyboardEvent<HTMLTextAreaElement>) => {
    const mod = event.metaKey || event.ctrlKey
    if (mod && event.key.toLowerCase() === 'f') {
      event.preventDefault()
      onShortcut?.('find')
      return
    }
    if (!canEdit) return
    if (mod && event.key.toLowerCase() === 'b') {
      event.preventDefault()
      onShortcut?.('bold')
      return
    }
    if (mod && event.key.toLowerCase() === 'i') {
      event.preventDefault()
      onShortcut?.('italic')
      return
    }
    if (mod && event.key.toLowerCase() === 'm') {
      event.preventDefault()
      onShortcut?.('math')
      return
    }
    const el = input.current
    if (!el) return

    if (event.key === 'Tab') {
      event.preventDefault()
      const start = el.selectionStart
      const end = el.selectionEnd
      const next = source.slice(0, start) + '  ' + source.slice(end)
      onChange(next)
      requestAnimationFrame(() => {
        el.setSelectionRange(start + 2, start + 2)
        position()
      })
      return
    }

    if (event.key === 'Enter' && !mod) {
      const start = el.selectionStart
      const end = el.selectionEnd
      const lineStart = source.lastIndexOf('\n', start - 1) + 1
      const currentLine = source.slice(lineStart, start)
      const indent = currentLine.match(/^[ \t]*/)?.[0] ?? ''
      const beginMatch = currentLine.trim().match(/^\\begin\{([a-zA-Z0-9*]+)\}$/)
      if (beginMatch && !source.slice(end).trimStart().startsWith(`\\end{${beginMatch[1]}}`)) {
        event.preventDefault()
        const insertion = `\n${indent}  \n${indent}\\end{${beginMatch[1]}}`
        const next = source.slice(0, start) + insertion + source.slice(end)
        onChange(next)
        const cursor = start + 1 + indent.length + 2
        requestAnimationFrame(() => {
          el.setSelectionRange(cursor, cursor)
          position()
        })
        return
      }
      if (indent) {
        event.preventDefault()
        const next = source.slice(0, start) + '\n' + indent + source.slice(end)
        onChange(next)
        const cursor = start + 1 + indent.length
        requestAnimationFrame(() => {
          el.setSelectionRange(cursor, cursor)
          position()
        })
      }
    }
  }

  return <div className="source-editor">
    <div className="line-numbers" ref={numbers} aria-hidden="true">
      {Array.from({ length: lineCount }, (_, i) => {
        const lineNumber = i + 1
        const issue = issueByLine.get(lineNumber)
        const cls = [
          'line-num',
          lineNumber === activeLine ? 'is-active' : '',
          issue ? 'has-' + issue.severity : '',
        ].filter(Boolean).join(' ')
        return <div key={i} className={cls} title={issue?.message}>
          {issue && <span className={'gutter-dot dot-' + issue.severity} />}
          <span>{lineNumber}</span>
        </div>
      })}
    </div>
    <div className="source-layer">
      <pre className="highlight-layer" ref={painted} aria-hidden="true">{tokens}{'\n'}</pre>
      <Textarea
        aria-label="LaTeX source"
        ref={input}
        value={source}
        readOnly={!canEdit}
        spellCheck={false}
        wrap="off"
        onKeyDown={onKeyDown}
        onScroll={sync}
        onSelect={position}
        onClick={position}
        onKeyUp={position}
        onChange={e => { onChange(e.target.value); position() }}
      />
    </div>
  </div>
}
