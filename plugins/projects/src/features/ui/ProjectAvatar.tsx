import { cn } from '@/ui/cn'

export function ProjectAvatar({ name, color, size = 24 }: { name: string; color: string; size?: number }) {
  return (
    <span aria-hidden="true" className={cn('inline-flex shrink-0 items-center justify-center font-semibold text-white', size > 20 ? 'rounded-md' : 'rounded-sm')} style={{ width: size, height: size, backgroundColor: color, fontSize: Math.round(size * 0.55) }}>
      {name.slice(0, 1).toUpperCase()}
    </span>
  )
}
