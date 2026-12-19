import { useState } from 'react'
import type { IssueFilterShareView, IssueFilterView } from '@/types/api'
import { httpApi } from '@/http/client'
import { Button, IconButton } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { Item, List } from '@/ui/List'
import { useAsyncResult } from '@/ui/hooks/useAsyncResult'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { attempt } from '../model/act'
import { XIcon } from 'lucide-react'

const NONE = { people: [], groups: [] }

export function ShareFilterDialog({ filter, onClose }: { filter: IssueFilterView; onClose: () => void }) {
  const t = useProjectsT()
  const [shares, setShares] = useState<IssueFilterShareView[]>([])
  const [text, setText] = useState('')
  useLoadOnChange(String(filter.id), () => void attempt(() => projectsApi.filterShares(filter.id)).then((found) => setShares(found ?? [])))
  const found = useAsyncResult(text.trim() === '' ? null : text.trim(), (q, signal) => httpApi.shareTargets(q, signal), NONE)
  const add = (body: { userId: number } | { groupId: number }) => void attempt(() => projectsApi.shareFilter(filter.id, body)).then((next) => { if (next) { setShares(next); setText('') } })
  const remove = (id: number) => void attempt(() => projectsApi.unshareFilter(filter.id, id)).then((next) => { if (next) setShares(next) })
  const candidates = [...found.people.map((person) => ({ key: `u${person.id}`, label: person.displayName, body: { userId: person.id } })), ...found.groups.map((group) => ({ key: `g${group.id}`, label: `${group.name} · ${t('prj.member.group')}`, body: { groupId: group.id } }))]
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={t('prj.filter.shareTitle', { name: filter.name })} width={440}>
      <div className="grid gap-3 pt-1">
        <TextField label={t('prj.filter.shareWith')} value={text} autoFocus onChange={(event) => setText(event.target.value)} />
        {candidates.length > 0 ? (
          <List label={t('prj.filter.shareWith')}>
            {candidates.slice(0, 6).map((entry) => <Item key={entry.key} onClick={() => add(entry.body)}>{entry.label}</Item>)}
          </List>
        ) : null}
        {shares.length === 0 ? <p className="text-sm text-muted-foreground">{t('prj.filter.notShared')}</p> : (
          <List label={t('prj.filter.sharedWith')}>
            {shares.map((share) => (
              <Item key={share.id}>
                <span className="flex-1 truncate">{share.name}</span>
                <IconButton small icon={XIcon} label={t('prj.filter.unshare')} onClick={() => remove(share.id)} />
              </Item>
            ))}
          </List>
        )}
      </div>
      <DialogActions>
        <Button variant="filled" onClick={onClose}>{t('prj.close')}</Button>
      </DialogActions>
    </Dialog>
  )
}
