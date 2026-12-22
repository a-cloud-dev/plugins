import type { ReactNode } from 'react'
import { useT } from '@/i18n'

export function SkipLink() {
  const t = useT()
  return (
    <a href="#main" className="sr-only rounded-sm bg-primary px-4 py-3 text-primary-foreground no-underline focus:not-sr-only focus:absolute focus:top-2 focus:left-4 focus:z-1400">
      {t('app.skip')}
    </a>
  )
}

export function TopBar({ children, busy }: { children: ReactNode; busy?: boolean }) {
  return (
    <header data-tw className="relative flex h-toolbar shrink-0 items-center gap-1 border-b border-border bg-sidebar pr-3 pl-2 sm:gap-2">
      {children}
      {busy ? (
        <span role="progressbar" className="absolute inset-x-0 bottom-0 h-0.5 overflow-hidden">
          <span className="block h-full w-2/5 animate-progress bg-primary" />
        </span>
      ) : null}
    </header>
  )
}

export function BarEnd({ children }: { children: ReactNode }) {
  return <div className="ml-auto flex items-center gap-1">{children}</div>
}
