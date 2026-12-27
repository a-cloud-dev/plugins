import { useEffect, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'

type Heading = { block: number; level: number; text: string }

export function Navigation({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const [headings, setHeadings] = useState<readonly Heading[] | null>(null)
  const { revision } = model.state.view
  useEffect(() => {
    const timer = setTimeout(() => void model.session.ask<{ headings: Heading[] }>('link.targets').then((found) => setHeadings(found?.headings ?? [])), headings ? 300 : 0)
    return () => clearTimeout(timer)
  }, [model.session, revision])
  return (
    <Pane words={['Navigation', 'Navigation']} left onClose={onClose}>
      {headings?.length === 0 ? <p className="soft">{say(['Give your headings a heading style, then they are listed here.', 'Gib deinen Überschriften eine Überschrift-Formatvorlage, dann stehen sie hier.'])}</p> : null}
      <ul className="outline">
        {headings?.map(({ block, level, text }) => (
          <li key={block}>
            <button type="button" className="entry" style={{ paddingLeft: 8 + (level - 1) * 14 }} onClick={() => void model.session.run('caret.set', { pos: { story: 'body', path: [block], off: 0 } })}>
              <span>{text}</span>
            </button>
          </li>
        ))}
      </ul>
    </Pane>
  )
}
