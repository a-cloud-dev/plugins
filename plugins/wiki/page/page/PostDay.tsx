import { DateField, Dialog, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { asDay, withDay } from '../shared/clock.ts'

export function PostDay({ page, posted, act, onClose }: { page: number; posted: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [day, setDay] = useState(asDay(new Date(posted)))
  const at = withDay(posted, day)
  const save = async () => {
    if (at !== null && (await act.run('put', `/pages/${page}/posted`, { at }, { done: t('saved') }))) onClose()
  }
  return (
    <Dialog title={t('blog.day')} open confirm={{ label: t('save'), disabled: act.busy || at === null }} onConfirm={() => void save()} onClose={onClose}>
      <DateField label={t('plan.day')} value={day} onChange={setDay} />
    </Dialog>
  )
}
