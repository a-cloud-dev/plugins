import { useEffect, type ReactNode } from 'react'
import { Popover } from '@/ui/Popover'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { cardPlace } from './cardPlace'

type Props = { at: { x: number; y: number }; side?: 'left' | 'right'; width: number; label: string; focus?: 'move' | 'frame'; onClose: () => void; children: ReactNode }

export function Card({ at, side = 'right', width, label, focus = 'move', onClose, children }: Props) {
  const phone = useIsPhone()
  const place = cardPlace(at, side, phone, focus === 'move', window.innerHeight)
  useEffect(() => {
    const previous = document.activeElement
    return () => {
      const isUseful = previous instanceof HTMLElement && previous.isConnected && previous !== document.body
      const target = isUseful ? previous : document.querySelector('main')
      target?.focus({ preventScroll: true })
    }
  }, [])
  return (
    <Popover target={place.at} open onOpenChange={(open) => (open ? undefined : onClose())} side={place.side} padding="none" width={width} label={label} focus={focus}>
      {children}
    </Popover>
  )
}
