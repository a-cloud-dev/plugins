export type FontGroup = 'sans' | 'serif' | 'mono' | 'handwriting'

export type LoadableFamily = { name: string; group: FontGroup; load: () => Promise<unknown> }

export const LOADABLE_FAMILIES: readonly LoadableFamily[] = [
  { name: 'Caveat', group: 'handwriting', load: () => import('./families/caveat.css') },
  { name: 'Crimson Pro', group: 'serif', load: () => import('./families/crimson-pro.css') },
  { name: 'DM Sans', group: 'sans', load: () => import('./families/dm-sans.css') },
  { name: 'Dancing Script', group: 'handwriting', load: () => import('./families/dancing-script.css') },
  { name: 'EB Garamond', group: 'serif', load: () => import('./families/eb-garamond.css') },
  { name: 'Inter', group: 'sans', load: () => import('./families/inter.css') },
  { name: 'JetBrains Mono', group: 'mono', load: () => import('./families/jetbrains-mono.css') },
  { name: 'Libre Baskerville', group: 'serif', load: () => import('./families/libre-baskerville.css') },
  { name: 'Lora', group: 'serif', load: () => import('./families/lora.css') },
  { name: 'Manrope', group: 'sans', load: () => import('./families/manrope.css') },
  { name: 'Merriweather', group: 'serif', load: () => import('./families/merriweather.css') },
  { name: 'Montserrat', group: 'sans', load: () => import('./families/montserrat.css') },
  { name: 'Nunito', group: 'sans', load: () => import('./families/nunito.css') },
  { name: 'Open Sans', group: 'sans', load: () => import('./families/open-sans.css') },
  { name: 'Oswald', group: 'sans', load: () => import('./families/oswald.css') },
  { name: 'Playfair Display', group: 'serif', load: () => import('./families/playfair-display.css') },
  { name: 'Raleway', group: 'sans', load: () => import('./families/raleway.css') },
  { name: 'Roboto', group: 'sans', load: () => import('./families/roboto.css') },
  { name: 'Roboto Mono', group: 'mono', load: () => import('./families/roboto-mono.css') },
  { name: 'Roboto Slab', group: 'serif', load: () => import('./families/roboto-slab.css') },
  { name: 'Source Code Pro', group: 'mono', load: () => import('./families/source-code-pro.css') },
  { name: 'Source Sans 3', group: 'sans', load: () => import('./families/source-sans-3.css') },
  { name: 'Source Serif 4', group: 'serif', load: () => import('./families/source-serif-4.css') },
  { name: 'Space Grotesk', group: 'sans', load: () => import('./families/space-grotesk.css') },
  { name: 'Ubuntu Sans', group: 'sans', load: () => import('./families/ubuntu-sans.css') },
  { name: 'Work Sans', group: 'sans', load: () => import('./families/work-sans.css') },
]
