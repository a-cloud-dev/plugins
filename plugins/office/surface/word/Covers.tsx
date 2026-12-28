import { FileX2 } from 'lucide-react'
import type { ReactNode } from 'react'
import { useWords, type Words } from '../core/words.ts'
import type { Action, Entry } from '../ui/ribbon.ts'
import type { Model } from './model.ts'

const PAGE = { width: 90, height: 127, edge: 11 }
const GREY = '#8a8a8a'
const INK = '#202124'

type Text = { y: number; size: number; colour: string; words: Words; bold?: boolean }
type Drawn = { middle?: boolean; under: (accent: string) => ReactNode; title: Text; subtitle: Text; foot: number }

const TITLE: Words = ['Title', 'Titel']
const SUBTITLE: Words = ['Subtitle', 'Untertitel']
const NAME: Words = ['Name', 'Name']
const DATE: Words = ['Date', 'Datum']
const ACCENT = 'accent'

const title = (y: number, size: number, colour: string): Text => ({ y, size, colour, words: TITLE, bold: true })
const subtitle = (y: number, colour: string, size = 6): Text => ({ y, size, colour, words: SUBTITLE })

const LOOKS: readonly (readonly [look: string, words: Words, drawn: Drawn])[] = [
  ['line', ['Line', 'Linie'], { under: (accent) => <path d="M11 57H79" stroke={accent} strokeWidth="1" />, title: title(53, 14, ACCENT), subtitle: subtitle(68, GREY), foot: 103 }],
  ['centred', ['Centred', 'Zentriert'], { middle: true, under: (accent) => <path d="M11 38H79M11 73H79" stroke={accent} strokeWidth="0.8" />, title: title(54, 13, ACCENT), subtitle: subtitle(65, GREY), foot: 100 }],
  ['filled', ['Coloured area', 'Farbfläche'], { under: (accent) => <rect x="6" y="27" width="78" height="44" fill={accent} />, title: title(48, 14, '#fff'), subtitle: subtitle(60, '#fff'), foot: 103 }],
  ['edge', ['Bar at the edge', 'Balken am Rand'], { under: (accent) => <path d="M7 39V67" stroke={accent} strokeWidth="2.4" />, title: title(51, 14, INK), subtitle: subtitle(64, ACCENT), foot: 100 }],
  ['large', ['Large title', 'Großer Titel'], { under: () => null, title: title(29, 21, ACCENT), subtitle: subtitle(42, INK, 8), foot: 88 }],
]

function Preview({ drawn, accent }: { drawn: Drawn; accent: string }) {
  const say = useWords()
  const place = drawn.middle ? { x: PAGE.width / 2, textAnchor: 'middle' as const } : { x: PAGE.edge }
  const texts: Text[] = [drawn.title, drawn.subtitle, { y: drawn.foot, size: 5, colour: INK, words: NAME, bold: true }, { y: drawn.foot + 8, size: 5, colour: GREY, words: DATE }]
  return (
    <svg width={PAGE.width} height={PAGE.height} viewBox={`0 0 ${PAGE.width} ${PAGE.height}`} aria-hidden>
      <rect width="100%" height="100%" fill="#fff" />
      {drawn.under(accent)}
      {texts.map(({ y, size, colour, words, bold }) => (
        <text key={y} {...place} y={y} fontSize={size} fontWeight={bold ? 700 : 400} fill={colour === ACCENT ? accent : colour}>
          {say(words)}
        </text>
      ))}
    </svg>
  )
}

const chosen = (look: string, words: Words): Action => ({ id: 'surface.cover', params: { look }, words })

function CoverSheet({ model, close }: { model: Model; close: () => void }) {
  const say = useWords()
  const { accent } = model.state.status
  return (
    <div className="look-sheet covers">
      <section>
        <div>
          {LOOKS.map(([look, words, drawn]) => (
            <button key={look} type="button" className="look" onClick={() => (close(), model.run(chosen(look, words)))}>
              <Preview drawn={drawn} accent={`#${accent}`} />
              <span>{say(words)}</span>
            </button>
          ))}
        </div>
      </section>
    </div>
  )
}

export const covers = (model: Model): readonly Entry[] => [
  { key: 'covers', offers: LOOKS.map(([look, words]) => chosen(look, words)), draw: (close) => <CoverSheet model={model} close={close} /> },
  ...(model.state.status.cover ? [{ line: true } as const, { id: 'surface.cover', params: { remove: true }, words: ['Remove cover page', 'Deckblatt entfernen'] as Words, icon: FileX2 }] : []),
]
