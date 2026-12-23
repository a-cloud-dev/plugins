import type { KeyboardEventHandler, ReactNode } from 'react'
import { Dialog as Root, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from './shadcn/dialog'
import { keepOpenOnToast } from './shadcn/toasts'
import { useIsPhone } from './hooks/useMediaQuery'
import { useReturnFocus } from './hooks/useReturnFocus'

type Props = {
  open: boolean
  onOpenChange: (open: boolean) => void
  title: string
  hideTitle?: boolean
  phoneBar?: ReactNode
  description?: string
  closeLabel?: string
  children?: ReactNode
  actions?: ReactNode
  secondary?: ReactNode
  width?: number
  fullOnPhone?: boolean
  focusFirstField?: boolean
  isText?: boolean
  onKeyDown?: KeyboardEventHandler<HTMLElement>
}

export function Dialog({ open, onOpenChange, title, hideTitle, phoneBar, description, closeLabel, children, actions, secondary, width, fullOnPhone, focusFirstField = true, isText = false, onKeyDown }: Props) {
  const full = useIsPhone() && fullOnPhone === true
  const bar = full ? phoneBar : undefined
  const focus = useReturnFocus()
  return (
    <Root open={open} onOpenChange={onOpenChange}>
      <DialogContent
        closeLabel={closeLabel}
        onKeyDown={onKeyDown}
        className={full ? 'flex flex-col overflow-hidden top-0 left-0 h-dvh max-h-dvh w-full max-w-none translate-x-0 translate-y-0 rounded-none border-0' : 'flex flex-col overflow-hidden'}
        style={full ? undefined : { maxWidth: `min(calc(100vw - 2rem), ${width ?? 560}px)` }} onInteractOutside={keepOpenOnToast}
        onOpenAutoFocus={(event) => {
          focus.remember(event)
          if (focusFirstField || !(event.target instanceof HTMLElement)) return
          event.preventDefault()
          event.target.focus()
        }}
        onCloseAutoFocus={focus.restore} {...(description ? {} : { 'aria-describedby': undefined })}>
        {bar ? <div data-slot="dialog-bar" className="-mt-2 -ml-2 flex items-center justify-between gap-2">{bar}</div> : null}
        <DialogHeader className={hideTitle ? 'sr-only' : undefined}>
          <DialogTitle>{title}</DialogTitle>
          {description ? <DialogDescription>{description}</DialogDescription> : null}
        </DialogHeader>
        {children ? <div {...(isText ? { tabIndex: 0, role: 'region', 'aria-label': title } : {})} className="-mx-5 min-h-0 min-w-0 flex-1 overflow-y-auto px-5 py-1 outline-none">{children}</div> : null}
        {actions && !bar ? <DialogFooter>{secondary ? <div className="sm:mr-auto">{secondary}</div> : null}{actions}</DialogFooter> : null}
      </DialogContent>
    </Root>
  )
}

export function DialogActions({ children }: { children: ReactNode }) {
  return <DialogFooter>{children}</DialogFooter>
}
