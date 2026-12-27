import { createRoot } from 'react-dom/client'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { CalendarApp } from '@/app/CalendarApp'
import type { Start } from '@/host/api'
import { connect } from '@/host/link'
import { sayWith } from '@/host/notices'
import { follow } from '@/host/theme'
import { notify } from '@/ui/hooks/snackbar'
import './calendar.css'

export default function draw(surface: SurfaceArea<never>): void {
  connect(surface)
  sayWith(notify)
  follow(surface.theme)
  surface.onTheme(follow)
  surface.onFocus(() => {
    if (document.activeElement !== document.body) return
    const place = document.querySelector<HTMLElement>('[data-awaits-focus]') ?? document.querySelector('main')
    place?.focus({ preventScroll: true })
  })
  const root = document.createElement('div')
  root.className = 'h-dvh'
  document.body.append(root)
  createRoot(root).render(<CalendarApp start={surface.data as Start} />)
}
