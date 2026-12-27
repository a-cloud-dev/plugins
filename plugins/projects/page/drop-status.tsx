import { Dialog, Select, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { statusSignal, useText } from './model.ts'
import type { Config } from './types.ts'

type Status = Config['statuses'][number]

type DropStatusProps = { status: Status; statuses: Status[]; onDrop: (heir: number) => void; onClose: () => void }

export function DropStatus({ status, statuses, onDrop, onClose }: DropStatusProps) {
  const t = useText()
  const others = statuses.filter((one) => one.id !== status.id)
  const near = others.find((one) => one.category === status.category) ?? others[0]
  const [heir, setHeir] = useState(String(near?.id ?? ''))
  return (
    <Dialog title={`${t('prj.delete')}: ${status.name}`} description={t('prj.sure.status')} open onClose={onClose}>
      <Select label={t('prj.sure.heir')} value={heir} options={others.map((one) => ({ value: String(one.id), label: one.name, signal: statusSignal(one, statuses) }))} onChange={setHeir} />
      <Buttons label={t('prj.delete')} disabled={heir === ''} danger onYes={() => onDrop(Number(heir))} onClose={onClose} />
    </Dialog>
  )
}
