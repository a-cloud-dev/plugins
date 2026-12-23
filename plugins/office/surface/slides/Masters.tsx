import { Fragment, useMemo } from 'react'
import { useWords } from '../core/words.ts'
import type { Model } from './model.ts'
import { Thumb } from './Thumb.tsx'
import { Thumbs } from './thumbs.ts'
import { layoutWords } from './names/layouts.ts'

export function Masters({ model, width }: { model: Model; width: number }) {
  const say = useWords()
  const { session, state, outline } = model
  const { view } = state
  const { target } = view
  const thumbs = useMemo(() => new Thumbs(session), [session])
  const open = (master: number, layout?: number) => void session.run('view.slideMaster', { master, ...(layout === undefined ? {} : { layout }) })
  const row = (master: number, layout: number | undefined, name: string) => {
    const chosen = target.kind === 'master' ? target.master === master && layout === undefined : target.kind === 'layout' && target.master === master && target.layout === layout
    return (
      <button type="button" role="option" className={layout === undefined ? 'slide master' : 'slide layout'} aria-selected={chosen} aria-current={chosen} title={name} aria-label={name} onClick={() => open(master, layout)}>
        <Thumb thumbs={thumbs} wanted={{ method: 'pattern', args: [master, layout], stamp: `${master}:${layout ?? '-'}:${view.revision}` }} width={layout === undefined ? width : width - 22} size={view.size} />
      </button>
    )
  }
  return (
    <div className="slides masters" role="listbox" aria-label={say(['Slide masters', 'Folienmaster'])}>
      {outline.masters.map(({ name, layouts }, master) => (
        <Fragment key={master}>
          {row(master, undefined, name)}
          {layouts.map((layout, at) => (
            <Fragment key={at}>{row(master, at, say(layoutWords(layout)))}</Fragment>
          ))}
        </Fragment>
      ))}
    </div>
  )
}
