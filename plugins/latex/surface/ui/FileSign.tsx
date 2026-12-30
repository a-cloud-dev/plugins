import { Icon } from '@a-cloud/ui/surface-react'
import type { Entry } from '../core/given.ts'
import { signOf } from './signs.ts'

const SIZE = 18
const OWN = {
  tex: ['M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z', 'M15.5 9V7.5h-7L12.5 12l-4 4.5h7V15'],
  code: ['m8 7-5 5 5 5', 'm16 7 5 5-5 5', 'm13.5 5-3 14'],
}

export function FileSign({ entry: { kind, path } }: { entry: Pick<Entry, 'kind' | 'path'> }) {
  if (kind === 'folder') return <span className="sign" data-tone="folder"><Icon name="folder" size={SIZE} filled /></span>
  const { icon, tone } = signOf(path)
  return (
    <span className="sign" data-tone={tone}>
      {icon === 'tex' || icon === 'code' ? (
        <svg width={SIZE} height={SIZE} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.75} strokeLinecap="round" strokeLinejoin="round" aria-hidden focusable={false}>
          {OWN[icon].map((line) => <path key={line} d={line} />)}
        </svg>
      ) : (
        <Icon name={icon} size={SIZE} />
      )}
    </span>
  )
}
