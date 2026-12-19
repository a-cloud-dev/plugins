import type { ButtonHTMLAttributes, InputHTMLAttributes, ReactNode, SelectHTMLAttributes, TextareaHTMLAttributes } from 'react'

type ButtonVariant = 'filled' | 'tonal' | 'outlined' | 'text'

export function Button({
  variant = 'outlined',
  compact = false,
  active = false,
  iconOnly = false,
  className = '',
  children,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: ButtonVariant
  compact?: boolean
  active?: boolean
  iconOnly?: boolean
}) {
  const classes = [
    'ac-btn',
    `ac-btn-${variant}`,
    compact ? 'ac-btn-compact' : '',
    iconOnly ? 'ac-btn-icon' : '',
    active ? 'ac-btn-active' : '',
    className,
  ]
    .filter(Boolean)
    .join(' ')
  return (
    <button type="button" className={classes} {...rest}>
      {children}
    </button>
  )
}

export function Input({ className = '', ...rest }: InputHTMLAttributes<HTMLInputElement>) {
  return <input className={`ac-input ${className}`} {...rest} />
}

export function Textarea({ className = '', ...rest }: TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return <textarea className={`ac-textarea ${className}`} {...rest} />
}

export function Select({ className = '', ...rest }: SelectHTMLAttributes<HTMLSelectElement>) {
  return <select className={`ac-select ${className}`} {...rest} />
}

export function Chip({
  tone = 'neutral',
  children,
}: {
  tone?: 'neutral' | 'primary' | 'success' | 'warning' | 'danger'
  children: ReactNode
}) {
  const toneClass = tone === 'neutral' ? '' : `ac-chip-${tone}`
  return <span className={`ac-chip ${toneClass}`}>{children}</span>
}

export function Toolbar({ children }: { children: ReactNode }) {
  return <div className="ac-toolbar">{children}</div>
}

export function ToolbarDivider() {
  return <span className="ac-divider" />
}

export function Modal({
  title,
  onClose,
  actions,
  children,
}: {
  title: string
  onClose: () => void
  actions?: ReactNode
  children: ReactNode
}) {
  return (
    <div className="ac-modal-backdrop" onClick={onClose}>
      <div className="ac-modal" onClick={(e) => e.stopPropagation()}>
        <div className="ac-row" style={{ justifyContent: 'space-between' }}>
          <h3 style={{ margin: 0, fontSize: 16, fontWeight: 600 }}>{title}</h3>
          <Button variant="text" iconOnly onClick={onClose} aria-label="Close">
            ×
          </Button>
        </div>
        {children}
        {actions ? (
          <div className="ac-row" style={{ justifyContent: 'flex-end', gap: 8 }}>
            {actions}
          </div>
        ) : null}
      </div>
    </div>
  )
}

export function EmptyState({
  icon,
  title,
  description,
  action,
}: {
  icon?: ReactNode
  title: string
  description?: string
  action?: ReactNode
}) {
  return (
    <div
      className="ac-col"
      style={{
        alignItems: 'center',
        justifyContent: 'center',
        textAlign: 'center',
        padding: 36,
        gap: 10,
        height: '100%',
      }}
    >
      {icon ? <div style={{ color: 'var(--color-muted-foreground)' }}>{icon}</div> : null}
      <div style={{ fontSize: 15, fontWeight: 600 }}>{title}</div>
      {description ? (
        <div className="ac-muted" style={{ maxWidth: 360, fontSize: 13 }}>
          {description}
        </div>
      ) : null}
      {action ? <div style={{ marginTop: 6 }}>{action}</div> : null}
    </div>
  )
}
