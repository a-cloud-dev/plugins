import { Disclosure } from '@acloud/plugin-sdk'
import { useEffect, useMemo, useRef, useState } from 'react'
import { BookOpen, Check, Clipboard, Code2, FileText, LibraryBig, Pencil, Plus, Search, ShieldCheck, GraduationCap, ScrollText, BookMarked, Layers3 } from 'lucide-react'
import { Button, Frame, Input, Modal, Properties, Property, RowButton, SegmentedControl, Select, StatusChip, Textarea, TextField, usePluginEditor } from '@acloud/plugin-sdk'
import { balancedBraces, fieldValue, newEntry, parse, plain, updateField, type Entry } from './bib'

type Draft = { key: string; type: string; title: string; author: string; year: string }
const types = ['article', 'book', 'inproceedings', 'incollection', 'techreport', 'thesis', 'misc']
const emptyDraft = (): Draft => ({ key: '', type: 'article', title: '', author: '', year: '' })

function typeLabel(type: string) {
  return ({ article: 'Article', book: 'Book', inproceedings: 'Conference paper', incollection: 'Book chapter', techreport: 'Report', thesis: 'Thesis', misc: 'Miscellaneous' } as Record<string, string>)[type] || type
}

function BookMark({ type, large = false }: { type: string; large?: boolean }) {
  const Icon = type === 'book' ? BookOpen : type === 'thesis' ? GraduationCap : type === 'inproceedings' ? Layers3 : type === 'incollection' ? BookMarked : ScrollText
  return <span aria-hidden="true" className={'ref-book type-' + type + (large ? ' large' : '')}>
    <span className="ref-book-lines" /><Icon size={large ? 24 : 15} strokeWidth={1.6} />
  </span>
}

export function App() {
  const [source, setSource] = useState('')
  const sourceRef = useRef('')
  const [selected, setSelected] = useState(0)
  const [query, setQuery] = useState('')
  const [filter, setFilter] = useState('all')
  const [sort, setSort] = useState<'source' | 'title' | 'year'>('source')
  const [mode, setMode] = useState<'library' | 'source'>('library')
  const [draft, setDraft] = useState<Draft | null>(null)
  const [adding, setAdding] = useState(false)
  const [notice, setNotice] = useState('')
  const [error, setError] = useState('')
  const editor = usePluginEditor(file => {
    sourceRef.current = file.text
    setSource(file.text)
    setSelected(0)
  })
  const library = useMemo(() => parse(source), [source])
  const current = library.entries[selected]
  const canEdit = editor.file?.canEdit ?? false

  useEffect(() => {
    editor.registerSaveHandler(() => editor.saveText(sourceRef.current))
  }, [editor.registerSaveHandler, editor.saveText])

  useEffect(() => {
    if (!notice) return
    const timer = window.setTimeout(() => setNotice(''), 3000)
    return () => window.clearTimeout(timer)
  }, [notice])

  function change(next: string) {
    sourceRef.current = next
    setSource(next)
    editor.setDirty(true)
  }

  function edit(entry?: Entry) {
    setAdding(!entry)
    setError('')
    setDraft(entry ? {
      key: entry.key, type: entry.type, title: fieldValue(entry, 'title'),
      author: fieldValue(entry, 'author'), year: fieldValue(entry, 'year'),
    } : emptyDraft())
  }

  function apply() {
    if (!draft) return
    if (!draft.key.trim() || /[\s,{}()]/.test(draft.key)) { setError('Enter a citation key without spaces or delimiters.'); return }
    if (![draft.title, draft.author, draft.year].every(balancedBraces)) { setError('Balance braces in each field before applying.'); return }
    if (!draft.title.trim()) { setError('A title is required.'); return }
    if (library.entries.some((e, i) => e.key === draft.key && (adding || i !== selected))) {
      setError('This citation key already exists.'); return
    }
    let next = source
    if (adding) {
      next += (next && !next.endsWith('\n') ? '\n' : '') + (next.trim() ? '\n' : '') +
        newEntry(draft.key, draft.type, draft.title, draft.author, draft.year) + '\n'
      setSelected(library.entries.length)
      setQuery('')
      setFilter('all')
    } else {
      let entry = parse(next).entries[selected]
      if (!entry) return
      for (const name of ['title', 'author', 'year'] as const) {
        if (fieldValue(entry, name) !== draft[name]) {
          next = updateField(next, entry, name, draft[name])
          const updated = parse(next).entries[selected]
          if (!updated || updated.key !== entry.key) { setError('Unable to update this entry. Edit it in Source mode.'); return }
          entry = updated
        }
      }
    }
    change(next)
    setDraft(null)
    setNotice(adding ? 'Reference added' : 'Reference updated')
  }

  async function copy() {
    if (!current) return
    try {
      await navigator.clipboard.writeText('\\cite{' + current.key + '}')
      setNotice('Citation copied')
    } catch {
      setNotice('Clipboard unavailable. Select the citation below to copy it.')
    }
  }

  const filtered = library.entries.map((entry, index) => ({ entry, index })).filter(({ entry }) =>
    (filter === 'all' || entry.type === filter) &&
    [entry.key, entry.type, ...entry.fields.map(f => plain(f.value))].join(' ').toLowerCase().includes(query.toLowerCase()),
  ).sort((a, b) => sort === 'title'
    ? fieldValue(a.entry, 'title').localeCompare(fieldValue(b.entry, 'title'))
    : sort === 'year' ? fieldValue(b.entry, 'year').localeCompare(fieldValue(a.entry, 'year')) : a.index - b.index)
  const kinds = [...new Set(library.entries.map(e => e.type))].sort()

  useEffect(() => {
    if (filtered.length && !filtered.some(item => item.index === selected)) setSelected(filtered[0].index)
  }, [source, query, filter, sort, selected])

  return <div className="ref-app">
    <header className="ref-header">
      <SegmentedControl label="Workspace view" value={mode} onChange={setMode} items={[
        { id: 'library', label: 'Library', icon: BookOpen },
        { id: 'source', label: 'Source', icon: Code2 },
      ]} />
      <Button variant="filled" disabled={!canEdit} onClick={() => edit()}><Plus size={16} /> Add reference</Button>
    </header>
    {mode === 'source' ? <section className="ref-source">
      <div className="ref-section-title"><Code2 size={18} /> BibTeX source</div>
      <Textarea aria-label="BibTeX source" value={source} readOnly={!canEdit} spellCheck={false} onChange={e => change(e.target.value)} />
    </section> : <main className="ref-workspace">
      <aside className="ref-list">
        <div className="ref-list-head">
          <div className="ref-list-heading"><span className="ref-eyebrow">COLLECTION</span><span className="ref-count">{library.entries.length}</span></div>
          <div className="ref-section-title">References</div>
          <div className="ref-search"><TextField label="Search references" value={query} onChange={e => setQuery(e.target.value)} trailing={<Search size={16} />} /></div>
          <div className="ref-filters">
            <Select aria-label="Filter by entry type" value={filter} onChange={e => setFilter(e.target.value)}>
              <option value="all">All types</option>
              {kinds.map(t => <option key={t} value={t}>{typeLabel(t)}</option>)}
            </Select>
            <Select aria-label="Sort references" value={sort} onChange={e => setSort(e.target.value as typeof sort)}>
              <option value="source">File order</option><option value="title">Title A–Z</option><option value="year">Newest first</option>
            </Select>
          </div>
        </div>
        <div className="ref-list-items">
          {filtered.map(({ entry, index }) => <RowButton type="button" className={'ref-item ' + (index === selected ? 'bg-selected text-selected-foreground' : '')} key={entry.start} onClick={() => setSelected(index)}>
            <BookMark type={entry.type} />
            <span className="ref-item-text"><strong>{fieldValue(entry, 'title') || entry.key}</strong>
              <small>{[fieldValue(entry, 'author'), fieldValue(entry, 'year')].filter(Boolean).join(' · ') || entry.key}</small></span>
          </RowButton>)}
          {!filtered.length && <p className="ref-muted">{query || filter !== 'all' ? 'No matching references.' : 'No references yet.'}</p>}
        </div>
      </aside>
      <section className="ref-detail">
        {current && filtered.length ? <div className="ref-detail-inner">
          <div className="ref-detail-top"><StatusChip label={typeLabel(current.type)} tone="primary" />
            <Button disabled={!canEdit} onClick={() => edit(current)}><Pencil size={15} /> Edit reference</Button>
          </div>
          <div className="ref-hero">
            <BookMark type={current.type} large />
            <div><div className="ref-eyebrow">BIBLIOGRAPHIC RECORD</div>
              <h2>{fieldValue(current, 'title') || current.key}</h2>
              <p className="ref-author">{fieldValue(current, 'author') || 'No author specified'}</p>
            </div>
          </div>
          <Frame tone="muted" className="ref-citation">
            <div className="ref-section-title"><Code2 size={16} /> TeX citation</div>
            <div className="ref-code-row"><code>{'\\cite{' + current.key + '}'}</code>
              <Button variant="outlined" compact onClick={() => void copy()}><Clipboard size={14} /> Copy</Button>
            </div>
          </Frame>
          <div className="ref-metadata-title">Publication details</div>
          <Properties label="Publication details" top>
            <Property label="Citation key">{current.key}</Property>
            <Property label="Year">{fieldValue(current, 'year') || '—'}</Property>
            {current.fields.filter(f => !['title', 'author', 'year'].includes(f.name)).map(f =>
              <Property key={f.start} label={f.name}>{plain(f.value)}</Property>)}
          </Properties>
          <div className="ref-raw"><Disclosure title="Original BibTeX entry"><pre>{source.slice(current.start, current.end)}</pre></Disclosure></div>
        </div> : <div className="ref-empty"><BookOpen size={30} /><h2>{library.entries.length ? 'No matching references' : 'Your literature library'}</h2><p>{library.entries.length ? 'Try another search or entry type.' : 'Add a reference or open Source to edit BibTeX directly.'}</p>
          {!library.entries.length && <Button variant="filled" disabled={!canEdit} onClick={() => edit()}><Plus size={16} /> Add reference</Button>}</div>}
      </section>
    </main>}
    <footer className="ref-footer"><ShieldCheck size={15} />
      <span>{library.issues.length ? library.issues.join(' · ') : 'BibTeX validation passed'}</span>
    </footer>
    {notice && <div className="ref-toast" role="status"><Check size={16} /> {notice}</div>}
    {draft && <Modal title={adding ? 'Add reference' : 'Edit reference'} onClose={() => setDraft(null)}
      actions={<><Button variant="text" onClick={() => setDraft(null)}>Cancel</Button><Button variant="filled" onClick={apply}>Apply</Button></>}>
      <div className="ref-form">
        <label>Entry type<Select value={draft.type} disabled={!adding} onChange={e => setDraft({ ...draft, type: e.target.value })}>
          {[...new Set([...types, draft.type])].map(t => <option key={t} value={t}>{t}</option>)}
        </Select></label>
        {(['key', 'title', 'author', 'year'] as const).map(name => <label key={name}>
          {{ key: 'Citation key', title: 'Title', author: 'Author', year: 'Year' }[name]}
          <Input value={draft[name]} disabled={name === 'key' && !adding} onChange={e => setDraft({ ...draft, [name]: e.target.value })} />
        </label>)}
        {error && <div role="alert" className="ref-error">{error}</div>}
      </div>
    </Modal>}
  </div>
}
