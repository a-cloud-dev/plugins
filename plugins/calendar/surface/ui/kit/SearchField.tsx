import type { InputHTMLAttributes, KeyboardEvent, FocusEvent, Ref } from 'react'
import { IconButton } from '../Button'
import { cn } from '../shadcn/utils'
import { SearchIcon, XIcon } from 'lucide-react'

type Props = {
  label: string
  placeholder: string
  clearLabel?: string
  value?: string
  defaultValue?: string
  name?: string
  inputRef?: Ref<HTMLInputElement>
  inputProps?: InputHTMLAttributes<HTMLInputElement>
  squareBottom?: boolean
  maxWidth?: number | string
  onChange?: (text: string) => void
  onClear?: () => void
  onKeyDown?: (event: KeyboardEvent<HTMLInputElement>) => void
  onFocus?: (event: FocusEvent<HTMLInputElement>) => void
}

export function SearchField({ label, placeholder, clearLabel, value, defaultValue, name, inputRef, inputProps, squareBottom = false, maxWidth, onChange, onClear, onKeyDown, onFocus }: Props) {
  return (
    <div
      role="search"
      data-slot="search-field"
      className={cn(
        'flex h-control w-full items-center gap-2 border border-input bg-background pr-0.5 pl-2.5 text-base transition-[border-color,box-shadow] duration-100 focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/25',
        squareBottom ? 'rounded-t-lg' : 'rounded-md',
      )}
      style={maxWidth === undefined ? undefined : { maxWidth }}
    >
      <SearchIcon className="size-4 shrink-0 text-subtle" />
      <input
        ref={inputRef}
        type="search"
        name={name}
        placeholder={placeholder}
        value={value}
        defaultValue={defaultValue}
        autoComplete="off"
        aria-label={label}
        enterKeyHint="search"
        onChange={onChange ? (event) => onChange(event.target.value) : undefined}
        onKeyDown={onKeyDown}
        onFocus={onFocus}
        className="h-full min-w-0 flex-1 bg-transparent outline-none placeholder:text-subtle [&::-webkit-search-cancel-button]:hidden"
        {...inputProps}
      />
      {value && onClear && clearLabel ? <IconButton small icon={XIcon} label={clearLabel} onClick={onClear} /> : null}
    </div>
  )
}
