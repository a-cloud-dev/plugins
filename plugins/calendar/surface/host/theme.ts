import type { SurfaceTheme } from '@a-cloud/ui/surface'

export function follow({ dark }: SurfaceTheme): void {
  document.documentElement.classList.toggle('dark', dark)
  document.documentElement.style.colorScheme = dark ? 'dark' : 'light'
}
