import type { MouseEvent, Ref } from 'react'
import { shownKeys, useWords, type Words } from '../core/words.ts'
import { use } from 'react'
import { LocaleContext } from '../core/words.ts'
import { Sign, type Mark } from './Sign.tsx'

type Props = { words: Words; sign: Mark; keys?: string; pressed?: boolean; expanded?: boolean; disabled?: boolean; onPress: (event: MouseEvent<HTMLButtonElement>) => void; ref?: Ref<HTMLButtonElement>; className?: string }

export function SignButton({ words, sign, keys, pressed, expanded, disabled = false, onPress, ref, className = '' }: Props) {
  const say = useWords()
  const locale = use(LocaleContext)
  const label = say(words)
  return (
    <button
      ref={ref}
      type="button"
      className={`ac-icon-button ac-large ${className}`}
      aria-label={label}
      title={keys ? `${label} (${shownKeys(keys, locale)})` : label}
      aria-pressed={pressed}
      aria-expanded={expanded}
      aria-haspopup={expanded === undefined ? undefined : 'true'}
      aria-keyshortcuts={keys?.replace('Mod', 'Control')}
      disabled={disabled}
      onClick={onPress}
    >
      <Sign name={sign} />
    </button>
  )
}
