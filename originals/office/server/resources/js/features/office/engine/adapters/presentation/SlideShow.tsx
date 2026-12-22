import { useRef, useState, type KeyboardEvent } from 'react'
import { ChevronLeftIcon, ChevronRightIcon, XIcon } from 'lucide-react'
import { Frame } from '@/ui/Box'
import { IconButton } from '@/ui/Button'
import { useT } from '@/i18n'
import { useElementSize } from '@/ui/hooks/useElementSize'
import { useRunWhen } from '@/ui/hooks/useRunWhen'
import { useFullscreen } from '@/ui/hooks/useFullscreen'
import type { EngineSession } from '@/ui/editor/engine/session'
import { SlideImage } from './SlideImage'
import { firstShown, showKey, stepSlide } from './showModel'
import { useDeckView } from './useDeckView'

type Props = { session: EngineSession; onExit: () => void }

export function SlideShow({ session, onExit }: Props) {
  const t = useT()
  const view = useDeckView(session)
  const frame = useRef<HTMLDivElement>(null)
  useRunWhen(true, () => frame.current?.focus())
  const size = useElementSize(frame)
  const [at, setAt] = useState(() => firstShown(view.slides, view.current))
  useFullscreen(frame)
  const fit = Math.min(size.width / view.slideSize.w, size.height / view.slideSize.h)
  const scale = Number.isFinite(fit) && fit > 0 ? fit : 1
  const onKeyDown = (event: KeyboardEvent) => {
    event.stopPropagation()
    if (event.target !== frame.current && (event.key === 'Enter' || event.key === ' ')) return
    const action = showKey(event.key)
    if (!action) return
    event.preventDefault()
    if (action === 'exit') onExit()
    else setAt((from) => stepSlide(view.slides, from, action === 'next' ? 1 : -1))
  }
  return (
    <div
      ref={frame}
      role="dialog"
      aria-modal
      aria-label={t('office.deck.present')}
      data-testid="slide-show"
      tabIndex={0}
      className="fixed inset-0 z-1400 flex items-center justify-center bg-foreground outline-none"
      onKeyDown={onKeyDown}
      onClick={() => setAt((from) => stepSlide(view.slides, from, 1))}
      onContextMenu={(event) => {
        event.preventDefault()
        setAt((from) => stepSlide(view.slides, from, -1))
      }}
    >
      <SlideImage session={session} page={at} scale={scale} slide={view.slideSize} revision={view.revision} className="bg-background" />
      <Frame className="absolute bottom-4 left-1/2 flex -translate-x-1/2 items-center gap-2 px-2 py-1 text-sm text-foreground shadow-sm" onClick={(event) => event.stopPropagation()}>
        <IconButton icon={ChevronLeftIcon} label={t('office.deck.previous')} disabled={stepSlide(view.slides, at, -1) === at} onClick={() => setAt((from) => stepSlide(view.slides, from, -1))} />
        <span>{t('office.deck.slideOf', { n: at + 1, total: view.slides.length })}</span>
        <IconButton icon={ChevronRightIcon} label={t('office.deck.next')} disabled={stepSlide(view.slides, at, 1) === at} onClick={() => setAt((from) => stepSlide(view.slides, from, 1))} />
        <IconButton icon={XIcon} label={t('office.deck.exit')} onClick={onExit} />
      </Frame>
      <span data-testid="slide-show-position" className="sr-only">
        {t('office.deck.slideOf', { n: at + 1, total: view.slides.length })}
      </span>
    </div>
  )
}
