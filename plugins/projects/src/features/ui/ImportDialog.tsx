import { useState } from 'react'
import type { IssueImportResult } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'

const LIMIT = 1_048_576

export function ImportDialog({ project, onClose }: { project: number; onClose: () => void }) {
  const t = useProjectsT()
  const [file, setFile] = useState<File | null>(null)
  const [result, setResult] = useState<IssueImportResult | null>(null)
  const tooLarge = file !== null && file.size > LIMIT
  const submit = async () => {
    if (!file || tooLarge) return
    const done = await act(async () => projectsApi.importCsv(project, { csv: await file.text() }))
    if (done) setResult(done)
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={t('prj.import.title')} description={t('prj.import.hint')} width={520}>
      <form onSubmit={(event) => { event.preventDefault(); void submit() }} className="grid gap-4 pt-1">
        <TextField label={t('prj.import.file')} type="file" accept=".csv,text/csv" onChange={(event) => { setResult(null); setFile(event.target instanceof HTMLInputElement ? (event.target.files?.[0] ?? null) : null) }} />
        {result ? (
          <div role="status" className="grid gap-1 text-sm">
            <p className="font-medium">{t('prj.import.done', { created: result.created, failed: result.failed.length })}</p>
            <ul className="max-h-40 overflow-y-auto text-muted-foreground">
              {result.failed.map((failure) => <li key={failure.row}>{t('prj.import.row', { row: failure.row, message: failure.message })}</li>)}
            </ul>
          </div>
        ) : null}
        <DialogActions>
          <Button variant="quiet" onClick={onClose}>{t('prj.close')}</Button>
          <Button variant="filled" type="submit" disabled={!file || tooLarge}>{t('prj.import.action')}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
