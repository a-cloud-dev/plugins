import { useState } from 'react'
import type { IssueFilterView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act } from '../model/act'

type Props = { query: string; filter?: IssueFilterView; onClose: () => void }

export function FilterDialog({ query, filter, onClose }: Props) {
  const t = useProjectsT()
  const [typed, setTyped] = useState<string | null>(null)
  const name = typed ?? filter?.name ?? ''
  const submit = async () => {
    const saved = await act(() => (filter ? projectsApi.renameFilter(filter.id, { name: name.trim(), query: filter.query }) : projectsApi.saveFilter({ name: name.trim(), query })))
    if (saved) onClose()
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={filter ? t('prj.filter.rename') : t('prj.filter.save')} width={400}>
      <form onSubmit={(event) => { event.preventDefault(); if (name.trim()) void submit() }}>
        <TextField label={t('prj.filter.name')} value={name} autoFocus onChange={(event) => setTyped(event.target.value)} />
        <DialogActions>
          <Button variant="quiet" onClick={onClose}>{t('prj.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={name.trim() === ''}>{t('prj.save')}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
