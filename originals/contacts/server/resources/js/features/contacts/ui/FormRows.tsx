import type { ReactNode } from 'react'
import { Button, IconButton } from '@/ui/Button'
import { Property } from '@/ui/kit'
import { useContactsT } from '../messages'
import { PlusIcon, XIcon } from 'lucide-react'

export function FormField({ label, children }: { label: string; children: ReactNode }) {
  return (
    <Property label={label}>
      <div className="flex w-full min-w-0 flex-col gap-2 py-1">{children}</div>
    </Property>
  )
}

export function RemovableRow({ onRemove, children }: { onRemove: () => void; children: ReactNode }) {
  const t = useContactsT()
  return (
    <div className="flex items-start gap-2">
      <div className="flex min-w-0 flex-1 items-start gap-2">{children}</div>
      <IconButton small icon={XIcon} label={t('con.row.remove')} onClick={onRemove} />
    </div>
  )
}

export function AddRow({ label, onClick }: { label: string; onClick: () => void }) {
  return (
    <div>
      <Button variant="quiet" compact icon={PlusIcon} onClick={onClick}>
        {label}
      </Button>
    </div>
  )
}
