import type { LucideIcon } from 'lucide-react'
import type { Ref } from 'react'
import { LocaleContext, shownKeys, useWords, type Words } from '../core/words.ts'
import { use } from 'react'

type Props = { icon: LucideIcon; words: Words; onPress: () => void; keys?: string | undefined; pressed?: boolean | undefined; off?: boolean | undefined; shown?: boolean | undefined; popup?: boolean | undefined; expanded?: boolean | undefined; className?: string | undefined; ref?: Ref<HTMLButtonElement> | undefined }

export function IconButton({ icon: Icon, words, onPress, keys, pressed, off, shown, popup, expanded, className = '', ref }: Props) {
  const say = useWords()
  const locale = use(LocaleContext)
  const label = say(words)
  return (
    <button
      ref={ref}
      type="button"
      className={`control ${shown ? 'labelled' : ''} ${className}`}
      title={keys ? `${label} (${shownKeys(keys, locale)})` : label}
      aria-label={shown ? undefined : label}
      aria-pressed={pressed}
      aria-haspopup={popup ? 'dialog' : undefined}
      aria-expanded={expanded}
      disabled={off}
      onClick={onPress}
    >
      <Icon size={18} strokeWidth={1.75} aria-hidden />
      {shown ? <span>{label}</span> : null}
    </button>
  )
}
