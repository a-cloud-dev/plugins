import { useEffect, useMemo, useRef } from 'react'
import { RowButton, SearchField, type ProjectSource } from '@acloud/plugin-sdk'

type Hit = { path: string; line: number; offset: number; excerpt: string }
const limit = 100

function matches(files: ProjectSource[], query: string) {
  const results: Hit[] = []
  if (!query) return results
  const term = new RegExp(query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), 'giu')
  for (const { path, text } of files) {
    let line = 1
    let previous = 0
    for (const match of text.matchAll(term)) {
      const offset = match.index
      for (; previous < offset; previous++) if (text[previous] === '\n') line++
      const before = text.slice(Math.max(0, offset - 20), offset).split('\n').at(-1) ?? ''
      const after = text.slice(offset, offset + query.length + 36).split('\n')[0]
      results.push({ path, line, offset, excerpt: (before + after).trim() })
      if (results.length === limit) return results
    }
  }
  return results
}

export function ProjectSearch({ files, query, change, jump }: {
  files: ProjectSource[]
  query: string
  change: (value: string) => void
  jump: (path: string, start: number, end: number) => void
}) {
  const input = useRef<HTMLInputElement>(null)
  useEffect(() => { input.current?.focus(); input.current?.select() }, [])
  const hits = useMemo(() => matches(files, query), [files, query])
  const open = (hit: Hit) => jump(hit.path, hit.offset, hit.offset + query.length)
  return <div className="side-panel">
    <div className="panel-title">Search project</div>
    <SearchField label="Search project" placeholder="Find in all files" clearLabel="Clear search" inputRef={input}
      value={query} onChange={change} onClear={() => change('')} onSubmit={() => { if (hits.length) open(hits[0]) }} />
    {query && <span role="status" className="search-summary">{hits.length === limit ? 'First 100 matches' : hits.length + (hits.length === 1 ? ' match' : ' matches')}</span>}
    {hits.map(hit => <RowButton key={hit.path + ':' + hit.offset} onClick={() => open(hit)}>
      <span className="search-hit">
        <span>{hit.path} · {hit.line}</span>
        <span>{hit.excerpt}</span>
      </span>
    </RowButton>)}
  </div>
}
