import { Fragment } from 'react'
import { useWords } from '../core/words.ts'
import type { Model } from './model.ts'
import { Pattern } from './Thumb.tsx'
import { layoutWords } from './names/layouts.ts'

export function Masters({ model, width }: { model: Model; width: number }) {
  const say = useWords()
  const { session, state, outline } = model
  const { view } = state
  const { target } = view
  const open = (master: number, layout?: number) => void session.run('view.slideMaster', { master, ...(layout === undefined ? {} : { layout }) })
  const row = (master: number, layout: number | undefined, name: string) => {
    const chosen = target.kind === 'master' ? target.master === master && layout === undefined : target.kind === 'layout' && target.master === master && target.layout === layout
    return (
      <button type="button" role="option" className={layout === undefined ? 'slide master' : 'slide layout'} aria-selected={chosen} aria-current={chosen} title={name} aria-label={name} onClick={() => open(master, layout)}>
        <Pattern model={model} master={master} layout={layout} width={layout === undefined ? width : width - 22} />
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
