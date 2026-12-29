import { Icon, type IconName } from '@a-cloud/ui/surface-react'
import type { MouseEvent } from 'react'
import { useWords, type Words } from '../core/words.ts'

type Props = { icon: IconName; words: Words; onPress: (event: MouseEvent<HTMLButtonElement>) => void; pressed?: boolean; off?: boolean }

export function Key({ icon, words, onPress, pressed, off = false }: Props) {
  const label = useWords()(words)
  return (
    <button type="button" className="ac-icon-button" title={label} aria-label={label} aria-pressed={pressed} disabled={off} onClick={onPress}>
      <Icon name={icon} size={18} />
    </button>
  )
}
