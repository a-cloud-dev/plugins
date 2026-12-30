import { avatarLook } from '@a-cloud/ui/surface'

export function stripes(): (department: string) => string {
  const known = new Map<string, string>()
  const probe = document.createElement('i')
  const point = new OffscreenCanvas(1, 1).getContext('2d', { willReadFrequently: true })
  return (department) => {
    const held = known.get(department)
    if (held !== undefined) return held
    const root = document.documentElement
    const isDark = root.classList.contains('dark')
    root.classList.remove('dark')
    document.body.append(probe)
    probe.style.color = `var(--signal-${avatarLook(department, true).signal})`
    if (point) {
      point.fillStyle = getComputedStyle(probe).color
      point.fillRect(0, 0, 1, 1)
    }
    probe.remove()
    root.classList.toggle('dark', isDark)
    const parts = [...(point?.getImageData(0, 0, 1, 1).data ?? [])].slice(0, 3)
    const colour = `#${parts.map((part) => part.toString(16).padStart(2, '0')).join('')}`
    known.set(department, colour)
    return colour
  }
}
