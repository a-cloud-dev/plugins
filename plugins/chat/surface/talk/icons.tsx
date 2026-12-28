import { icon as drawn, type IconName as KitIconName } from '@a-cloud/ui/surface'
import type { MouseEvent } from 'react'
import { keepFocus } from './ready.ts'

const SHAPES = {
  smile: 'M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14ZM7.4 11.5c.6 1 1.5 1.6 2.6 1.6s2-.6 2.6-1.6M7.8 8.2v.1M12.2 8.2v.1',
  thread: 'M4 4.5h12v8.5H9l-3.5 3v-3H4zM7 7.5h6M7 10h4',
  forward: 'M11.5 5 16 9.5 11.5 14M16 9.5H8a4 4 0 0 0-4 4V15',
  save: 'M6 3.5h8v13l-4-3-4 3z',
  more: 'M10 5v.1M10 10v.1M10 15v.1',
  bold: 'M6.5 4.5h4.2a2.7 2.7 0 0 1 0 5.4H6.5zM6.5 9.9h5a2.8 2.8 0 0 1 0 5.6h-5z',
  italic: 'M8.5 4.5h5M6.5 15.5h5M11.5 4.5l-3 11',
  strike: 'M4 10h12M13.5 6.5c-.5-1.3-1.8-2-3.5-2-2 0-3.4 1-3.4 2.6 0 .8.3 1.4.9 1.9M6.5 13.2c.4 1.5 1.7 2.3 3.6 2.3 2 0 3.5-1 3.5-2.7 0-.4-.1-.8-.3-1.1',
  code: 'M7 6 3.5 10 7 14M13 6l3.5 4-3.5 4',
  bullet: 'M8 5.5h8M8 10h8M8 14.5h8M4.5 5.5v.1M4.5 10v.1M4.5 14.5v.1',
  number: 'M9 5.5h7M9 10h7M9 14.5h7M4 4.5l1-.5v3.5M3.8 12.5h2l-2 3h2',
  quote: 'M4.5 4.5v11M8 6.5h8M8 10h8M8 13.5h5',
  filter: 'M3.500 6h13M6 10h8M8.500 14h3',
  answer: 'M8.500 5 4 9.500 8.500 14M4 9.500h8a4 4 0 0 1 4 4V15',
  info: 'M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14ZM10 9.200v4.300M10 6.500v.1',
  add: 'M8 9.500a2.800 2.800 0 1 0 0-5.600 2.800 2.800 0 0 0 0 5.600ZM3 16c.300-2.700 2.300-4.200 5-4.200s4.700 1.500 5 4.200M15.500 6v5M13 8.500h5',
  read: 'm2.500 10.500 3.500 3.500 7-8M9.500 13l1 1 7-8',
  attach: 'm14.5 9-5 5a3 3 0 0 1-4.3-4.3l5.5-5.5a2 2 0 0 1 2.9 2.9l-5.5 5.4a1 1 0 0 1-1.4-1.4L11.5 6.5',
  mention: 'M10 13a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM13 7v4.2c0 1 .6 1.8 1.6 1.8 1.3 0 1.9-1.3 1.9-3a6.5 6.5 0 1 0-2.7 5.3',
  send: 'M3.5 4 17 10 3.5 16l1.8-6zM5.3 10H11',
  close: 'm5.5 5.5 9 9M14.5 5.5l-9 9',
  bell: 'M5.5 13.5V9a4.5 4.5 0 0 1 9 0v4.5l1 1h-11zM8.5 16.5h3',
  pin: 'M7 3.5h6M8 3.5v5L5.5 11.5h9L12 8.5v-5M10 11.5v5',
  folder: 'M3 5.500h5l1.500 2H17v8H3z',
  file: 'M5.5 3.5h6l3 3v10h-9zM11.5 3.5v3h3',
  down: 'M10 4v11M5.5 11l4.5 4.5 4.5-4.5',
  people: 'M7.5 9.5a2.8 2.8 0 1 0 0-5.6 2.8 2.8 0 0 0 0 5.6ZM2.5 16c.3-2.7 2.3-4.2 5-4.2s4.7 1.5 5 4.2M13 4.2a2.7 2.7 0 0 1 0 5.1M14.5 12c1.8.5 2.8 1.9 3 4',
  calendar: 'M4 5h12v11.5H4zM4 8.5h12M7 3v3.5M13 3v3.5',
  channel: 'M7.5 3.5 6 16.5M14 3.5l-1.5 13M3.5 7.5h13.5M3 12.5h13.5',
  lock: 'M5.5 9h9v7.5h-9zM7.3 9V6.5a2.7 2.7 0 0 1 5.4 0V9',
  phone: 'M5 3.5h2.5L9 7.5 7.2 8.8a9 9 0 0 0 4 4l1.3-1.8 4 1.5V15a1.5 1.5 0 0 1-1.6 1.5C9 16.100 3.900 11 3.500 5.100A1.500 1.500 0 0 1 5 3.500Z',
  check: 'm4.5 10.5 3.500 3.500 7.500-8',
  plus: 'M10 4v12M4 10h12',
  back: 'M12.5 4 6.5 10l6 6',
  fold: 'm7.5 5 5 5-5 5',
  large: 'M11.500 4H16v4.500M16 4l-5 5M8.500 16H4v-4.500M4 16l5-5',
  search: 'M9 14.500a5.500 5.500 0 1 0 0-11 5.500 5.500 0 0 0 0 11ZM13 13l3.500 3.500',
  edit: 'm4 16 .8-3.500L13 4.300l2.700 2.700-8.200 8.200zM11.500 6l2.700 2.700',
  star: 'm10 3.500 2 4.200 4.500.6-3.300 3.200.8 4.500-4-2.200-4 2.200.8-4.500L3.500 8.300 8 7.700z',
  important: 'M10 4v8M10 15.500v.1',
  hide: 'M3 10s2.500-4.500 7-4.500S17 10 17 10s-2.500 4.500-7 4.500S3 10 3 10ZM4 4l12 12',
  poll: 'M4.5 16V9.5M10 16V4M15.5 16v-4.500',
  format: 'M4 15.5 8 5l4 10.5M5.4 12h5.2M13 15.5h4',
} as const

export type IconName = keyof typeof SHAPES

export const Icon = ({ name }: { name: IconName }) => (
  <svg viewBox="0 0 20 20" width="18" height="18" fill="none" stroke="currentColor" strokeWidth={name === 'more' ? 2.4 : 1.5} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d={SHAPES[name]} />
  </svg>
)

export const KitIcon = ({ name, label }: { name: KitIconName; label: string }) => <span className="kit-icon" role="img" aria-label={label} title={label} ref={(place) => place?.replaceChildren(drawn(name, { size: 14 }))} />

type Props = { icon: IconName; label: string; onPress: (event: MouseEvent<HTMLButtonElement>) => void; pressed?: boolean; disabled?: boolean; tabbable?: boolean; expanded?: boolean; opens?: boolean }

export const Tool = ({ icon, label, onPress, pressed, disabled, tabbable = true, expanded, opens }: Props) => (
  <button type="button" className="tool" aria-label={label} title={label} aria-pressed={pressed} aria-expanded={expanded} aria-haspopup={opens ? 'menu' : undefined} disabled={disabled} tabIndex={tabbable ? 0 : -1} onMouseDown={keepFocus} onClick={onPress}>
    <Icon name={icon} />
  </button>
)
