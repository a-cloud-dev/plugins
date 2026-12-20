import { useMemo, useState } from 'react'
import { BookMarked, BookOpen, Plus } from 'lucide-react'
import {
  Button,
  Modal,
  SearchField,
  SegmentedControl,
  SelectField,
  StatusChip,
  TextField,
  TextareaField,
  ToolbarButton,
  type ProjectSource,
} from '@acloud/plugin-sdk'
import { parseBibEntries } from '../../tools/bibtex.js'

type BibEntry = {
  type: string
  key: string
  fields: Record<string, string>
}

type Props = {
  files: ProjectSource[]
  mainSource: string
  canEdit: boolean
  onCite: (key: string) => void
  onChangeStyle: (style: string) => void
  onAddEntry: (bibtex: string) => Promise<void>
  onOpenBibFile: (path: string) => void
}

const STYLES = ['plain', 'unsrt', 'alpha', 'abbrv', 'ieee'] as const

export function BibtexPanel({ files, mainSource, canEdit, onCite, onChangeStyle, onAddEntry, onOpenBibFile }: Props) {
  const [query, setQuery] = useState('')
  const [modalOpen, setModalOpen] = useState(false)
  const [addMode, setAddMode] = useState<'form' | 'raw'>('form')
  const [entryType, setEntryType] = useState('article')
  const [key, setKey] = useState('')
  const [author, setAuthor] = useState('')
  const [title, setTitle] = useState('')
  const [venue, setVenue] = useState('')
  const [year, setYear] = useState('2026')
  const [pages, setPages] = useState('')
  const [doi, setDoi] = useState('')
  const [rawBib, setRawBib] = useState('')
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')

  const bibFiles = useMemo(() => files.filter(f => f.path.toLowerCase().endsWith('.bib')), [files])

  const entries = useMemo(() => {
    const out: (BibEntry & { file: string })[] = []
    for (const file of bibFiles) {
      for (const parsed of parseBibEntries(file.text) as BibEntry[]) {
        out.push({ ...parsed, file: file.path })
      }
    }
    return out
  }, [bibFiles])

  const citedKeys = useMemo(() => {
    const keys = new Set<string>()
    for (const file of files) {
      if (!/\.(?:tex|ltx)$/i.test(file.path)) continue
      for (const match of file.text.matchAll(/\\cite[a-zA-Z]*\*?(?:\[[^\]]*\])*\{([^{}]+)\}/g)) {
        for (const k of match[1].split(',')) {
          const clean = k.trim()
          if (clean) keys.add(clean)
        }
      }
    }
    return keys
  }, [files])

  const currentStyle = useMemo(() => {
    const match = mainSource.match(/\\bibliographystyle\{([^{}]+)\}/)
    return match?.[1]?.trim() || 'plain'
  }, [mainSource])

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    if (!q) return entries
    return entries.filter(e =>
      e.key.toLowerCase().includes(q) ||
      (e.fields.title || '').toLowerCase().includes(q) ||
      (e.fields.author || '').toLowerCase().includes(q) ||
      (e.fields.year || '').includes(q),
    )
  }, [entries, query])

  const submitEntry = async () => {
    if (busy) return
    let snippet = ''
    if (addMode === 'raw') {
      if (!rawBib.trim() || !rawBib.includes('@')) {
        setError('Paste a valid BibTeX entry starting with @article{...}.')
        return
      }
      snippet = rawBib.trim()
    } else {
      const cleanKey = key.trim() || `${(author.split(/[,\s]+/)[0] || 'ref').toLowerCase()}${year.trim() || '2026'}`
      if (!title.trim()) {
        setError('Title is required.')
        return
      }
      const venueField = entryType === 'inproceedings' ? 'booktitle' : entryType === 'book' ? 'publisher' : 'journal'
      const lines = [`@${entryType}{${cleanKey},`]
      if (author.trim()) lines.push(`  author = {${author.trim()}},`)
      lines.push(`  title = {${title.trim()}},`)
      if (venue.trim()) lines.push(`  ${venueField} = {${venue.trim()}},`)
      if (year.trim()) lines.push(`  year = {${year.trim()}},`)
      if (pages.trim()) lines.push(`  pages = {${pages.trim()}},`)
      if (doi.trim()) lines.push(`  doi = {${doi.trim()}},`)
      lines[lines.length - 1] = lines[lines.length - 1].replace(/,$/, '')
      lines.push('}')
      snippet = lines.join('\n')
    }
    setBusy(true)
    setError('')
    try {
      await onAddEntry(snippet)
      setModalOpen(false)
      setKey('')
      setAuthor('')
      setTitle('')
      setVenue('')
      setPages('')
      setDoi('')
      setRawBib('')
    } catch {
      setError('Could not save BibTeX entry.')
    } finally {
      setBusy(false)
    }
  }

  return <div className="side-panel">
    <div className="panel-title">
      <BookOpen size={14} /> BibTeX ({entries.length})
      <div className="spacer" />
      {canEdit && <ToolbarButton icon={Plus} label="Add BibTeX reference" onClick={() => { setError(''); setModalOpen(true) }} />}
    </div>

    <div className="panel-controls">
      <SearchField value={query} onChange={setQuery} placeholder="Search references…" label="Search BibTeX" />
      <SelectField
        label="Citation style"
        value={currentStyle}
        disabled={!canEdit}
        onChange={event => onChangeStyle(event.target.value)}
      >
        {STYLES.map(s => <option key={s} value={s}>{s}</option>)}
      </SelectField>
    </div>

    <div className="panel-list">
      {filtered.map(entry => {
        const isCited = citedKeys.has(entry.key)
        return <div className="bib-card" key={`${entry.file}:${entry.key}`}>
          <div className="pkg-head">
            <span className="bib-key">@{entry.key}</span>
            <StatusChip tone={isCited ? 'success' : 'neutral'} label={isCited ? 'Cited' : entry.type} />
          </div>
          <div className="bib-title">{entry.fields.title || entry.key}</div>
          <div className="bib-meta">
            {[entry.fields.author, entry.fields.journal || entry.fields.booktitle || entry.fields.publisher, entry.fields.year]
              .filter(Boolean)
              .join(' · ')}
          </div>
          <div className="pkg-actions">
            <Button variant="tonal" compact disabled={!canEdit} onClick={() => onCite(entry.key)}>
              <BookMarked size={13} /> Cite
            </Button>
            <Button variant="text" compact onClick={() => onOpenBibFile(entry.file)}>
              Edit .bib
            </Button>
          </div>
        </div>
      })}
      {!filtered.length && <p className="panel-empty">
        {entries.length ? 'No matching citations.' : 'No BibTeX entries yet. Click + to add a reference.'}
      </p>}
    </div>

    {modalOpen && <Modal
      title="Add BibTeX reference"
      onClose={() => { if (!busy) setModalOpen(false) }}
      actions={<>
        <Button variant="text" disabled={busy} onClick={() => setModalOpen(false)}>Cancel</Button>
        <Button variant="filled" disabled={busy} onClick={() => void submitEntry()}>Add to references.bib</Button>
      </>}
    >
      <SegmentedControl
        label="Input mode"
        value={addMode}
        items={[
          { id: 'form', label: 'Structured' },
          { id: 'raw', label: 'Paste BibTeX' },
        ]}
        onChange={setAddMode}
      />
      {addMode === 'form' ? <>
        <SelectField label="Entry type" value={entryType} onChange={e => setEntryType(e.target.value)}>
          <option value="article">Journal Article</option>
          <option value="inproceedings">Conference Paper</option>
          <option value="book">Book</option>
          <option value="misc">Preprint / Misc</option>
        </SelectField>
        <TextField label="Citation key (optional)" value={key} onChange={e => setKey(e.target.value)} />
        <TextField label="Authors (e.g. Doe, Jane and Smith, Alex)" value={author} onChange={e => setAuthor(e.target.value)} />
        <TextField label="Title" value={title} onChange={e => setTitle(e.target.value)} />
        <TextField label={entryType === 'inproceedings' ? 'Booktitle / Conference' : entryType === 'book' ? 'Publisher' : 'Journal'} value={venue} onChange={e => setVenue(e.target.value)} />
        <div className="two-col-fields">
          <TextField label="Year" value={year} onChange={e => setYear(e.target.value)} />
          <TextField label="Pages" value={pages} onChange={e => setPages(e.target.value)} />
        </div>
        <TextField label="DOI (optional)" value={doi} onChange={e => setDoi(e.target.value)} />
      </> : <TextareaField label="Raw BibTeX entry" value={rawBib} onChange={e => setRawBib(e.target.value)} rows={8} />}
      {error && <span role="alert" className="modal-error">{error}</span>}
    </Modal>}
  </div>
}
