import type { ReactNode } from 'react'

export function NavSection({ title, action, children }: { title?: string; action?: ReactNode; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-px">
      {title ? (
        <div className="mt-3 mb-0.5 flex h-dense items-center pr-0.5 pl-2">
          <h2 className="flex-1 truncate text-xs font-medium text-subtle">{title}</h2>
          {action}
        </div>
      ) : null}
      {children}
    </section>
  )
}
