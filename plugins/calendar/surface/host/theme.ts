import type { SurfaceTheme } from '@a-cloud/ui/surface'

const HALF_BRIGHT = 128 * 3

export function isDark({ dark, tokens }: Pick<SurfaceTheme, 'dark' | 'tokens'>): boolean {
  const parts = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(tokens.background ?? '')
  if (!parts) return dark
  return parts.slice(1).reduce((sum, part) => sum + Number.parseInt(part, 16), 0) < HALF_BRIGHT
}

export function follow(theme: SurfaceTheme): void {
  const dark = isDark(theme)
  document.documentElement.classList.toggle('dark', dark)
  document.documentElement.style.colorScheme = dark ? 'dark' : 'light'
}
