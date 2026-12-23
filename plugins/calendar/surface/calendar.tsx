import { createRoot } from 'react-dom/client'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { CalendarApp } from '@/app/CalendarApp'
import type { Start } from '@/host/api'
import { connect } from '@/host/link'
import './calendar.css'

export default function draw(surface: SurfaceArea<never>): void {
  connect(surface)
  const root = document.createElement('div')
  root.className = 'h-dvh'
  document.body.append(root)
  createRoot(root).render(<CalendarApp start={surface.data as Start} />)
}
