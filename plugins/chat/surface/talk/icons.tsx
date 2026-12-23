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
  attach: 'm14.5 9-5 5a3 3 0 0 1-4.3-4.3l5.5-5.5a2 2 0 0 1 2.9 2.9l-5.5 5.4a1 1 0 0 1-1.4-1.4L11.5 6.5',
  mention: 'M10 13a3 3 0 1 0 0-6 3 3 0 0 0 0 6ZM13 7v4.2c0 1 .6 1.8 1.6 1.8 1.3 0 1.9-1.3 1.9-3a6.5 6.5 0 1 0-2.7 5.3',
  send: 'M3.5 4 17 10 3.5 16l1.8-6zM5.3 10H11',
  close: 'm5.5 5.5 9 9M14.5 5.5l-9 9',
  bell: 'M5.5 13.5V9a4.5 4.5 0 0 1 9 0v4.5l1 1h-11zM8.5 16.5h3',
  pin: 'M7 3.5h6M8 3.5v5L5.5 11.5h9L12 8.5v-5M10 11.5v5',
  file: 'M5.5 3.5h6l3 3v10h-9zM11.5 3.5v3h3',
  down: 'M10 4v11M5.5 11l4.5 4.5 4.5-4.5',
  format: 'M4 15.5 8 5l4 10.5M5.4 12h5.2M13 15.5h4',
} as const

export type IconName = keyof typeof SHAPES

export const Icon = ({ name }: { name: IconName }) => (
  <svg viewBox="0 0 20 20" width="18" height="18" fill="none" stroke="currentColor" strokeWidth={name === 'more' ? 2.4 : 1.5} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d={SHAPES[name]} />
  </svg>
)

type Props = { icon: IconName; label: string; onPress: () => void; pressed?: boolean; disabled?: boolean; tabbable?: boolean; expanded?: boolean }

export const Tool = ({ icon, label, onPress, pressed, disabled, tabbable = true, expanded }: Props) => (
  <button type="button" className="tool" aria-label={label} title={label} aria-pressed={pressed} aria-expanded={expanded} disabled={disabled} tabIndex={tabbable ? 0 : -1} onMouseDown={(event) => event.preventDefault()} onClick={onPress}>
    <Icon name={icon} />
  </button>
)
