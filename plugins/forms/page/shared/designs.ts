export const DESIGNS = [
  { name: 'sea', signal: 'blue' },
  { name: 'hills', signal: 'green' },
  { name: 'dunes', signal: 'orange' },
  { name: 'dusk', signal: 'violet' },
  { name: 'tiles', signal: 'teal' },
  { name: 'confetti', signal: 'pink' },
  { name: 'sun', signal: 'amber' },
  { name: 'lines', signal: 'gray' },
] as const

export const START_SIGNS = {
  blank: { icon: 'plus', signal: 'gray' },
  feedback: { icon: 'star', signal: 'blue' },
  registration: { icon: 'calendar', signal: 'green' },
  order: { icon: 'checklist', signal: 'orange' },
  request: { icon: 'inbox', signal: 'gray' },
  quiz: { icon: 'accept', signal: 'pink' },
} as const

export const PICTURES = ['image/png', 'image/jpeg', 'image/webp', 'image/gif', 'image/avif']
