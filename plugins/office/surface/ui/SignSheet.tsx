import { useState } from 'react'
import { useWords, type Words } from '../core/words.ts'
import { base64 } from './files.ts'
import { SIGNS } from './signs.ts'

export type ChosenSign = { name: string; words: Words; svg: SVGSVGElement }

const PIXELS = 256

export async function signPicture(svg: SVGSVGElement): Promise<string> {
  const source = svg.cloneNode(true) as SVGSVGElement
  source.setAttribute('width', String(PIXELS))
  source.setAttribute('height', String(PIXELS))
  source.setAttribute('stroke', '#000000')
  const picture = new Image()
  picture.src = `data:image/svg+xml,${encodeURIComponent(new XMLSerializer().serializeToString(source))}`
  await picture.decode()
  const canvas = document.createElement('canvas')
  canvas.width = PIXELS
  canvas.height = PIXELS
  canvas.getContext('2d')?.drawImage(picture, 0, 0, PIXELS, PIXELS)
  const drawn = await new Promise<Blob | null>((done) => canvas.toBlob(done, 'image/png'))
  return drawn ? base64(drawn) : ''
}

export function SignSheet({ onChoose }: { onChoose: (sign: ChosenSign) => void }) {
  const say = useWords()
  const [query, setQuery] = useState('')
  const wanted = query.trim().toLowerCase()
  const found = SIGNS.map(([kind, list]) => [kind, list.filter(([, , words]) => words.some((word) => word.toLowerCase().includes(wanted)))] as const).filter(([, list]) => list.length > 0)
  return (
    <div className="shape-sheet signs">
      <input type="search" className="ac-field" value={query} placeholder={say(['Search icons', 'Piktogramme durchsuchen'])} aria-label={say(['Search icons', 'Piktogramme durchsuchen'])} onChange={(event) => setQuery(event.currentTarget.value)} />
      {found.map(([kind, list]) => (
        <section key={kind[0]}>
          <h2>{say(kind)}</h2>
          <div>
            {list.map(([name, Icon, words]) => (
              <button
                key={name}
                type="button"
                title={say(words)}
                aria-label={say(words)}
                onClick={(event) => {
                  const svg = event.currentTarget.querySelector('svg')
                  if (svg) onChoose({ name, words, svg })
                }}
              >
                <Icon size={22} strokeWidth={1.8} aria-hidden />
              </button>
            ))}
          </div>
        </section>
      ))}
      {found.length === 0 ? <p>{say(['No icon has this name.', 'Kein Piktogramm heißt so.'])}</p> : null}
    </div>
  )
}
