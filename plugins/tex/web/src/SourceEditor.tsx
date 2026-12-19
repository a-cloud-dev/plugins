import { useMemo, useRef, type RefObject } from 'react'
import { Textarea } from '@acloud/plugin-sdk'

function highlight(source: string) {
  return source.split(/(%[^\n]*|\\[a-zA-Z]+\*?|\\[^a-zA-Z]|\$[^$\n]*\$|[{}\[\]])/g).map((token, index) => {
    const kind = token.startsWith('%') ? 'comment' : token.startsWith('\\') ? 'command' : token.startsWith('$') ? 'math' : /^[{}\[\]]$/.test(token) ? 'brace' : ''
    return kind ? <span className={'syntax-' + kind} key={index}>{token}</span> : token
  })
}

export function SourceEditor({ source, canEdit, input, onChange, onPosition }: {
  source: string
  canEdit: boolean
  input: RefObject<HTMLTextAreaElement | null>
  onChange: (value: string) => void
  onPosition: (offset: number, line: number, column: number) => void
}) {
  const painted = useRef<HTMLPreElement>(null)
  const numbers = useRef<HTMLDivElement>(null)
  const tokens = useMemo(() => highlight(source), [source])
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
  return <div className="source-editor">
    <div className="line-numbers" ref={numbers} aria-hidden="true">
      {source.split('\n').map((_, i) => <div key={i}>{i + 1}</div>)}
    </div>
    <div className="source-layer">
      <pre className="highlight-layer" ref={painted} aria-hidden="true">{tokens}{'\n'}</pre>
      <Textarea aria-label="LaTeX source" ref={input} value={source} readOnly={!canEdit} spellCheck={false} wrap="off"
        onScroll={sync} onSelect={position} onClick={position} onKeyUp={position}
        onChange={e => { onChange(e.target.value); position() }} />
    </div>
  </div>
}
