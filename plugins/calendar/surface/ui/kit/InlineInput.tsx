import type { Ref, ChangeEventHandler, FocusEvent, FocusEventHandler, InputHTMLAttributes, KeyboardEventHandler, MouseEventHandler, ReactNode } from 'react'
import { cn } from '../shadcn/utils'

type Props = {
  value?: string
  defaultValue?: string
  onChange?: ChangeEventHandler<HTMLInputElement | HTMLTextAreaElement>
  onKeyDown?: KeyboardEventHandler<HTMLElement>
  onBlur?: FocusEventHandler<HTMLElement>
  onFocus?: FocusEventHandler<HTMLElement>
  onClick?: MouseEventHandler<HTMLElement>
  placeholder?: string
  label: string
  multiline?: boolean
  startIcon?: ReactNode
  endAdornment?: ReactNode
  readOnly?: boolean
  disabled?: boolean
  autoFocus?: boolean
  selectOnFocus?: boolean
  variant?: 'plain' | 'outlined' | 'title' | 'filled'
  pill?: boolean
  align?: 'left' | 'center' | 'right'
  width?: number | string
  height?: number
  fitContent?: boolean
  textareaRef?: Ref<HTMLTextAreaElement>
  className?: string
  inputProps?: InputHTMLAttributes<HTMLInputElement> & Record<`data-${string}`, string | undefined>
}

const VARIANTS = {
  outlined: 'border-input bg-background px-3 focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/25',
  filled: 'border-transparent bg-muted px-3 focus-within:border-ring focus-within:bg-background focus-within:ring-3 focus-within:ring-ring/25',
  plain: 'border-transparent hover:bg-accent focus-within:border-ring focus-within:bg-background focus-within:ring-3 focus-within:ring-ring/25 focus-within:hover:bg-background',
  title: 'rounded-none border-x-0 border-t-0 border-input px-0 focus-within:border-primary text-xl font-semibold tracking-tight',
}

const CONTROL_HEIGHT = 32

const ALIGN = { left: 'text-left', center: 'text-center', right: 'text-right' }

export function InlineInput({ value, defaultValue, onChange, onKeyDown, onBlur, onFocus, onClick, placeholder, label, multiline, startIcon, endAdornment, readOnly, disabled, autoFocus, selectOnFocus, variant = 'outlined', align = 'left', width, height = CONTROL_HEIGHT, fitContent, className, inputProps, textareaRef }: Props) {
  const size = fitContent && value !== undefined ? `${Math.max(value.length, placeholder?.length ?? 1) + 1}ch` : undefined
  const focus = (event: FocusEvent<HTMLInputElement | HTMLTextAreaElement>) => {
    if (selectOnFocus) event.target.select()
    onFocus?.(event)
  }
  const shared = { value, defaultValue, onChange, onKeyDown, onBlur, onClick, onFocus: focus, placeholder, readOnly, disabled, autoFocus, 'aria-label': label }
  const field = 'min-w-0 flex-1 bg-transparent text-inherit outline-none placeholder:text-subtle disabled:cursor-not-allowed'
  return (
    <div
      data-slot="inline-input"
      className={cn('flex items-center gap-1.5 border px-2 text-base text-foreground transition-[background-color,box-shadow] duration-100 has-disabled:opacity-40', 'rounded-md', VARIANTS[variant], (readOnly || disabled) && 'hover:bg-transparent', multiline && 'items-start py-1.5', className)}
      style={{ width: size ?? width, height: multiline ? undefined : height, minHeight: height }}
    >
      {startIcon}
      {multiline ? (
        <textarea {...shared} ref={textareaRef} rows={1} className={cn(field, 'field-sizing-content resize-none p-0', ALIGN[align])} />
      ) : (
        <input {...shared} {...inputProps} className={cn(field, 'self-center p-0', ALIGN[align])} />
      )}
      {endAdornment}
    </div>
  )
}
