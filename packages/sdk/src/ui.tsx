import { isValidElement, type ButtonHTMLAttributes, type ComponentProps, type ReactNode } from 'react'
import {
  Button as CoreButton, Dialog, Empty, Input, SelectField, StatusChip,
  Textarea, Toolbar as CoreToolbar, ToolbarDivider,
} from '../../../.core-ui'

export { Input, Textarea, ToolbarDivider }

type ButtonVariant = 'filled' | 'tonal' | 'outlined' | 'text'

export function Button({
  variant = 'outlined', active = false, iconOnly = false, className = '', children, ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant
  compact?: boolean
  active?: boolean
  iconOnly?: boolean
}) {
  return (
    <CoreButton
      variant={variant}
      aria-label={iconOnly ? rest.title : undefined}
      aria-pressed={active || undefined}
      className={['ac-btn', iconOnly ? 'size-dense p-0' : '', active ? 'bg-selected text-selected-foreground' : '', className].join(' ')}
      {...rest}
    >
      {children}
    </CoreButton>
  )
}

type SelectProps = Omit<ComponentProps<typeof SelectField>, 'label'> & {
  'aria-label'?: string
  className?: string
  style?: React.CSSProperties
}

export function Select({ className = '', style, 'aria-label': label, ...rest }: SelectProps) {
  return <div className={'ac-select ' + className} style={style}>
    <SelectField {...rest} label={label ?? rest.name ?? 'Select option'} />
  </div>
}

export function Chip({ tone = 'neutral', children }: {
  tone?: 'neutral' | 'primary' | 'success' | 'warning' | 'danger'
  children: ReactNode
}) {
  const text = typeof children === 'string' || typeof children === 'number'
  return <StatusChip tone={tone === 'danger' ? 'error' : tone} label={text ? String(children) : ''} icon={text ? undefined : children} />
}

export function Toolbar({ children, label = 'Editor' }: { children: ReactNode; label?: string }) {
  return <div className="ac-toolbar"><CoreToolbar label={label}>{children}</CoreToolbar></div>
}

export function Modal({ title, onClose, actions, children }: {
  title: string
  onClose: () => void
  actions?: ReactNode
  children: ReactNode
}) {
  return <Dialog open title={title} closeLabel="Close" onOpenChange={open => { if (!open) onClose() }} actions={actions}>
    <div className="ac-col" style={{ gap: 12 }}>{children}</div>
  </Dialog>
}

export function EmptyState({ icon, title, description, action }: {
  icon?: ReactNode
  title: string
  description?: string
  action?: ReactNode
}) {
  return <Empty layout="fill" icon={isValidElement(icon) ? icon.type as ComponentProps<typeof Empty>['icon'] : undefined} title={title} body={description} action={action} />
}
