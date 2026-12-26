import { AVATAR_SIGNALS, AVATAR_BG, signalOf } from './theme/signal'
import { cn } from './shadcn/utils'

export function initialsOf(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean)
  const first = parts[0]?.[0] ?? '?'
  const last = parts.length > 1 ? (parts[parts.length - 1]?.[0] ?? '') : ''
  return `${first}${last}`.toUpperCase()
}

type Props = { name: string; id?: number; size?: number; label?: string; src?: string | null; color?: string; square?: boolean }

const DARKEST_FOR_BLACK_TEXT = 0.1791

export function readableOn(color: string): '#000000' | '#ffffff' {
  const [red = 0, green = 0, blue = 0] = [1, 3, 5].map((start) => {
    const channel = Number.parseInt(color.slice(start, start + 2), 16) / 255
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4
  })
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue > DARKEST_FOR_BLACK_TEXT ? '#000000' : '#ffffff'
}

export function Avatar({ name, size = 32, label, src, color, square = false }: Props) {
  return (
    <span
      data-slot="avatar"
      role={label ? 'img' : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
      data-initials={src ? undefined : square ? initialsOf(name).slice(0, 1) : initialsOf(name)}
      className={cn('inline-flex shrink-0 items-center justify-center font-semibold select-none before:content-[attr(data-initials)]', square ? (size > 20 ? 'rounded-md' : 'rounded-sm') : 'rounded-full', src ? 'bg-muted' : color ? undefined : AVATAR_BG[signalOf(name, AVATAR_SIGNALS)])}
      style={{ width: size, height: size, fontSize: Math.max(Math.round(size * (square ? 0.55 : 0.4)), 8), ...(color && { backgroundColor: color, color: readableOn(color) }) }}
    >
      {src ? <img src={src} alt="" loading="lazy" decoding="async" className="size-full rounded-full object-cover" /> : null}
    </span>
  )
}
