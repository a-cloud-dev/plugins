import { useMemo, useState } from 'react'
import { Check, Package, Plus, Trash2, Upload } from 'lucide-react'
import {
  Button,
  Modal,
  SearchField,
  SegmentedControl,
  StatusChip,
  TextField,
  TextareaField,
  ToolbarButton,
  type ProjectSource,
} from '@acloud/plugin-sdk'
import { PACKAGE_CATALOG, detectUsedPackages, type TexPackageSpec } from './packageCatalog'

type Props = {
  mainSource: string
  files: ProjectSource[]
  canEdit: boolean
  hasProject: boolean
  onTogglePackage: (spec: TexPackageSpec, active: boolean) => Promise<void>
  onInstallCustom: (name: string, ext: '.sty' | '.cls', source: string) => Promise<void>
}

export function PackagesPanel({ mainSource, files, canEdit, hasProject, onTogglePackage, onInstallCustom }: Props) {
  const [query, setQuery] = useState('')
  const [filter, setFilter] = useState<'all' | 'active' | 'extra'>('all')
  const [busyId, setBusyId] = useState<string | null>(null)
  const [customOpen, setCustomOpen] = useState(false)
  const [customName, setCustomName] = useState('')
  const [customExt, setCustomExt] = useState<'.sty' | '.cls'>('.sty')
  const [customCode, setCustomCode] = useState('')
  const [customError, setCustomError] = useState('')

  const used = useMemo(() => detectUsedPackages(mainSource), [mainSource])
  const projectPackages = useMemo(
    () => new Set(files.filter(f => /\.(?:sty|cls)$/i.test(f.path)).map(f => f.path.split('/').pop()?.replace(/\.(?:sty|cls)$/i, '') ?? '')),
    [files],
  )

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase()
    return PACKAGE_CATALOG.filter(spec => {
      const isActive = used.has(spec.id) || projectPackages.has(spec.id)
      if (filter === 'active' && !isActive) return false
      if (filter === 'extra' && spec.bundled) return false
      if (!q) return true
      return (
        spec.name.toLowerCase().includes(q) ||
        spec.description.toLowerCase().includes(q) ||
        spec.category.toLowerCase().includes(q)
      )
    })
  }, [query, filter, used, projectPackages])

  const runToggle = async (spec: TexPackageSpec, currentlyActive: boolean) => {
    if (busyId || !canEdit) return
    setBusyId(spec.id)
    try {
      await onTogglePackage(spec, currentlyActive)
    } finally {
      setBusyId(null)
    }
  }

  const installCustom = async () => {
    const clean = customName.trim().replace(/\.(?:sty|cls)$/i, '')
    if (!clean || !/^[a-zA-Z0-9_-]+$/.test(clean)) {
      setCustomError('Use letters, digits, hyphens, or underscores for the package name.')
      return
    }
    if (!customCode.trim()) {
      setCustomError('Paste the .sty or .cls package contents.')
      return
    }
    setBusyId('custom')
    setCustomError('')
    try {
      await onInstallCustom(clean, customExt, customCode)
      setCustomOpen(false)
      setCustomName('')
      setCustomCode('')
    } catch {
      setCustomError('Could not save package into project.')
    } finally {
      setBusyId(null)
    }
  }

  return <div className="side-panel">
    <div className="panel-title">
      <Package size={14} /> Packages &amp; Libs
      <div className="spacer" />
      {hasProject && canEdit && (
        <ToolbarButton icon={Upload} label="Install custom .sty or .cls" onClick={() => { setCustomError(''); setCustomOpen(true) }} />
      )}
    </div>

    <div className="panel-controls">
      <SearchField value={query} onChange={setQuery} placeholder="Search TeX packages…" label="Search packages" />
      <SegmentedControl
        label="Package filter"
        value={filter}
        block
        items={[
          { id: 'all', label: 'All' },
          { id: 'active', label: `Active (${used.size})` },
          { id: 'extra', label: 'Installable' },
        ]}
        onChange={setFilter}
      />
    </div>

    <div className="panel-list">
      {filtered.map(spec => {
        const inPreamble = used.has(spec.id)
        const inProject = projectPackages.has(spec.id)
        const active = inPreamble
        const disabled = !canEdit || busyId !== null || (!spec.bundled && !hasProject && !inProject)
        return <div className="pkg-card" key={spec.id}>
          <div className="pkg-head">
            <span className="pkg-name">{spec.name}</span>
            <StatusChip tone={active ? 'success' : spec.bundled ? 'neutral' : 'primary'} label={active ? 'Active' : spec.bundled ? 'TeX Live' : 'Install'} />
          </div>
          <p className="pkg-desc">{spec.description}</p>
          <div className="pkg-actions">
            {active ? (
              <Button variant="text" compact disabled={disabled} onClick={() => void runToggle(spec, true)}>
                <Trash2 size={13} /> Remove
              </Button>
            ) : (
              <Button variant="tonal" compact disabled={disabled} onClick={() => void runToggle(spec, false)}>
                {busyId === spec.id ? 'Installing…' : <><Plus size={13} /> {spec.bundled || inProject ? 'Use package' : 'Install & use'}</>}
              </Button>
            )}
            {inProject && !inPreamble && <StatusChip tone="neutral" label="in project" />}
            {inPreamble && <Check size={14} className="pkg-check" />}
          </div>
        </div>
      })}
      {!filtered.length && <p className="panel-empty">No matching packages. Use the upload button to add a custom .sty or .cls library.</p>}
    </div>

    {customOpen && <Modal
      title="Install custom LaTeX package"
      onClose={() => { if (!busyId) setCustomOpen(false) }}
      actions={<>
        <Button variant="text" disabled={busyId !== null} onClick={() => setCustomOpen(false)}>Cancel</Button>
        <Button variant="filled" disabled={busyId !== null || !customName.trim() || !customCode.trim()} onClick={() => void installCustom()}>
          Install to packages/
        </Button>
      </>}
    >
      <TextField label="Package name" value={customName} onChange={e => setCustomName(e.target.value)} />
      <SegmentedControl
        label="Package file type"
        value={customExt}
        items={[
          { id: '.sty', label: '.sty (Package)' },
          { id: '.cls', label: '.cls (Document class)' },
        ]}
        onChange={setCustomExt}
      />
      <TextareaField label="LaTeX package source" value={customCode} onChange={e => setCustomCode(e.target.value)} rows={8} />
      <span className="ac-muted">Saved to packages/{customName.trim() || 'mypkg'}{customExt} and automatically resolved by the compiler.</span>
      {customError && <span role="alert" className="modal-error">{customError}</span>}
    </Modal>}
  </div>
}
