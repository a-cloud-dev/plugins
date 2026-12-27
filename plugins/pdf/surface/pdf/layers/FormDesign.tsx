import { Trash2 } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Field, FieldPlace } from '../model.ts'
import { grown, moved, shifted, useDragging } from './dragging.ts'

function Planned({ field, place, scale }: { field: Field; place: FieldPlace; scale: number }) {
  const { session, frame } = useHost()
  const say = useWords()
  const chosen = useFrame((held) => held.field === field.name)
  const { box, page } = place
  const { shift, start } = useDragging(true, (by, size) => session.act({ on: 'form', do: 'place', name: field.name, place: place.place, page, area: size ? grown(box, by, scale) : moved(box, by, scale) }))
  const remove = () => {
    frame.set({ field: null })
    void session.act({ on: 'form', do: 'remove', name: field.name })
  }
  return (
    <div className={`piece planned ${chosen ? 'chosen' : ''}`} style={shifted(box, scale, shift)}>
      <button type="button" aria-label={field.hint ?? field.name} aria-pressed={chosen} onPointerDown={chosen ? start(false) : undefined} onClick={() => frame.set({ field: field.name, tool: 'select' })}>
        {box[2] * scale > 40 ? field.name : ''}
      </button>
      {chosen ? <i data-handle="" onPointerDown={start(true)} /> : null}
      {chosen && !shift ? (
        <div className="mini" role="toolbar" aria-label={say(['Field', 'Feld'])} style={{ position: 'absolute', left: 0, top: box[3] * scale + 10 }}>
          <IconButton icon={Trash2} words={['Delete', 'Löschen']} keys="Delete" onPress={remove} />
        </div>
      ) : null}
    </div>
  )
}

export function FormDesign({ page, scale }: { page: number; scale: number }) {
  const fields = useSession((state) => state.view.fields)
  const on = useFrame((frame) => frame.panel === 'form')
  const may = useMay('change')
  if (!on || !may) return null
  return <div className="pieces">{fields.flatMap((field) => field.places.filter((place) => place.page === page).map((place) => <Planned key={`${field.name}.${place.place}`} field={field} place={place} scale={scale} />))}</div>
}
