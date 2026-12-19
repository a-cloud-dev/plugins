import { useState, type ReactNode } from 'react'
import { Button, IconButton } from '@/ui/Button'
import { TextField } from '@/ui/Fields'
import { Section } from '@/ui/Section'
import { useScope } from '../state/context'
import { Trash2Icon } from 'lucide-react'

export function Block({ title, hint, children }: { title: string; hint?: string; children: ReactNode }) {
  return <Section framed title={title} hint={hint}>{children}</Section>
}

export function ItemRow({ children, onRemove, removeLabel }: { children: ReactNode; onRemove?: () => void; removeLabel: string }) {
  return (
    <div className="flex min-h-row items-center gap-3 border-b border-border">
      <div className="flex min-w-0 flex-1 items-center gap-3 text-sm">{children}</div>
      {onRemove ? <IconButton small icon={Trash2Icon} label={removeLabel} onClick={onRemove} /> : null}
    </div>
  )
}

export function AddName({ label, extra, onAdd }: { label: string; extra?: ReactNode; onAdd: (name: string) => void }) {
  const { t } = useScope()
  const [name, setName] = useState('')
  return (
    <form onSubmit={(event) => { event.preventDefault(); if (name.trim()) { onAdd(name.trim()); setName('') } }} className="flex items-end gap-3 pt-2">
      <div className="max-w-80 flex-1"><TextField label={label} value={name} onChange={(event) => setName(event.target.value)} /></div>
      {extra}
      <Button variant="outlined" type="submit" disabled={name.trim() === ''}>{t('prj.add')}</Button>
    </form>
  )
}
