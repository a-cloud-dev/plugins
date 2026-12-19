import { useEffect, useMemo, useRef, useState } from 'react'
import { BookOpen, Check, Clipboard, Code2, FileText, LibraryBig, Pencil, Plus, Search, ShieldCheck } from 'lucide-react'
import { Button, Chip, Input, Modal, Select, Textarea, usePluginEditor } from '@acloud/plugin-sdk'
import { balancedBraces, fieldValue, newEntry, parse, plain, updateField, type Entry } from './bib'

type Draft = { key: string; type: string; title: string; author: string; year: string }
const types = ['article', 'book', 'inproceedings', 'incollection', 'techreport', 'thesis', 'misc']
const emptyDraft = (): Draft => ({ key: '', type: 'article', title: '', author: '', year: '' })

export function App() {
  const [source, setSource] = useState('')
  const sourceRef = useRef('')
  const [selected, setSelected] = useState(0)
  const [query, setQuery] = useState('')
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
    [entry.key, entry.type, ...entry.fields.map(f => plain(f.value))].join(' ').toLowerCase().includes(query.toLowerCase()),
  )

  return <div className="ref-app">
    <header className="ref-header">
      <div className="ref-brand"><div className="ref-mark"><LibraryBig size={23} /></div>
        <div><div className="ref-eyebrow">BIBTEX WORKSPACE</div><h1>References</h1></div>
      </div>
      <div className="ref-actions">
        <Button variant={mode === 'library' ? 'tonal' : 'text'} onClick={() => setMode('library')}><BookOpen size={16} /> Library</Button>
        <Button variant={mode === 'source' ? 'tonal' : 'text'} onClick={() => setMode('source')}><Code2 size={16} /> Source</Button>
        <Button variant="filled" disabled={!canEdit} onClick={() => edit()}><Plus size={16} /> Add reference</Button>
      </div>
    </header>
    {mode === 'source' ? <section className="ref-source">
      <div className="ref-section-title"><Code2 size={18} /> BibTeX source</div>
      <Textarea aria-label="BibTeX source" value={source} readOnly={!canEdit} spellCheck={false} onChange={e => change(e.target.value)} />
    </section> : <main className="ref-workspace">
      <aside className="ref-list">
        <div className="ref-list-head">
          <div className="ref-section-title">Library <Chip>{library.entries.length}</Chip></div>
          <div className="ref-search"><Search size={16} /><Input aria-label="Search references" placeholder="Search references" value={query} onChange={e => setQuery(e.target.value)} /></div>
        </div>
        <div className="ref-list-items">
          {filtered.map(({ entry, index }) => <button type="button" className={'ref-item ' + (index === selected ? 'selected' : '')} key={entry.start} onClick={() => setSelected(index)}>
            <span className="ref-item-icon"><FileText size={17} /></span>
            <span className="ref-item-text"><strong>{fieldValue(entry, 'title') || entry.key}</strong>
              <small>{[fieldValue(entry, 'author'), fieldValue(entry, 'year')].filter(Boolean).join(' · ') || entry.key}</small></span>
          </button>)}
          {!filtered.length && <p className="ref-muted">{query ? 'No matching references.' : 'No references yet.'}</p>}
        </div>
      </aside>
      <section className="ref-detail">
        {current ? <>
          <div className="ref-detail-top"><Chip tone="primary">{current.type}</Chip>
            <Button disabled={!canEdit} onClick={() => edit(current)}><Pencil size={15} /> Edit reference</Button>
          </div>
          <div className="ref-eyebrow">REFERENCE DETAILS</div>
          <h2>{fieldValue(current, 'title') || current.key}</h2>
          <p className="ref-author">{fieldValue(current, 'author') || 'No author specified'}</p>
          <div className="ref-meta">
            <div><small>Citation key</small><strong>{current.key}</strong></div>
            <div><small>Year</small><strong>{fieldValue(current, 'year') || '—'}</strong></div>
            {current.fields.filter(f => !['title', 'author', 'year'].includes(f.name)).map(f =>
              <div key={f.start}><small>{f.name}</small><strong>{plain(f.value)}</strong></div>)}
          </div>
          <div className="ref-citation">
            <div className="ref-section-title"><Code2 size={17} /> TeX citation</div>
            <div className="ref-code-row"><code>{'\\cite{' + current.key + '}'}</code>
              <Button variant="tonal" onClick={() => void copy()}><Clipboard size={15} /> Copy</Button>
            </div>
          </div>
          <details className="ref-raw"><summary>Original BibTeX entry</summary><pre>{source.slice(current.start, current.end)}</pre></details>
        </> : <div className="ref-empty"><BookOpen size={32} /><h2>Your literature library</h2><p>Add a reference or open Source to edit BibTeX directly.</p>
          <Button variant="filled" disabled={!canEdit} onClick={() => edit()}><Plus size={16} /> Add reference</Button></div>}
      </section>
    </main>}
    <footer className="ref-footer"><ShieldCheck size={15} />
      <span>{library.issues.length ? library.issues.join(' · ') : 'BibTeX validation passed'}</span>
      <span className="ref-footer-right">{editor.dirty ? 'Unsaved changes' : 'Saved'}</span>
      {editor.dirty && <Button compact variant="tonal" disabled={editor.saving || !canEdit} onClick={() => editor.saveText(sourceRef.current)}>Save</Button>}
    </footer>
    {notice && <div className="ref-toast" role="status"><Check size={16} /> {notice}</div>}
    {draft && <Modal title={adding ? 'Add reference' : 'Edit reference'} onClose={() => setDraft(null)}
      actions={<><Button variant="text" onClick={() => setDraft(null)}>Cancel</Button><Button variant="filled" onClick={apply}>Apply</Button></>}>
      <div className="ref-form">
        <label>Entry type<Select value={draft.type} disabled={!adding} onChange={e => setDraft({ ...draft, type: e.target.value })}>
          {[...new Set([...types, draft.type])].map(t => <option key={t}>{t}</option>)}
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
