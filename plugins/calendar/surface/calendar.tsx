import { createRoot } from 'react-dom/client'
import type { SurfaceArea, SurfaceTheme } from '@a-cloud/ui/surface'
import { CalendarApp } from '@/app/CalendarApp'
import type { Start } from '@/host/api'
import { connect } from '@/host/link'
import './calendar.css'

function follow({ dark }: SurfaceTheme): void {
  document.documentElement.classList.toggle('dark', dark)
  document.documentElement.style.colorScheme = dark ? 'dark' : 'light'
}

export default function draw(surface: SurfaceArea<never>): void {
  connect(surface)
  follow(surface.theme)
  surface.onTheme(follow)
  const root = document.createElement('div')
  root.className = 'h-dvh'
  document.body.append(root)
  createRoot(root).render(<CalendarApp start={surface.data as Start} />)
}
