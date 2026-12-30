import { useCall, useState, useT, useVisit, type Json, type SurfaceHandle } from '@a-cloud/ui'
import { get, post, type Lens } from './generated.ts'
import { fieldsOf, idsOf, pictureOf, sightOf, spanOf, type Picture } from './picture.ts'

type Told = { key: number; message: string; undo?: () => void }
export type Tell = (message: string, undo?: () => void) => void

export function useTold(): { told: Told | null; tell: Tell } {
  const [told, setTold] = useState<Told | null>(null)
  const tell: Tell = (message, undo) => setTold((before) => ({ key: (before?.key ?? 0) + 1, message, ...(undo ? { undo } : {}) }))
  return { told, tell }
}

type Place = { canvas: SurfaceHandle; lens: Lens; album: number | null; someone: number | null; folder: number | null; query: string; view: string; tell: Tell }

function useMarks({ canvas, album, someone, tell }: Place) {
  const t = useT()
  const call = useCall()
  const change = async (path: ReturnType<typeof post>, data: object) => {
    const { errors } = await call('post', path, data)
    const isDone = Object.keys(errors ?? {}).length === 0
    if (!isDone) tell(t('failed'))
    return isDone
  }
  const star = async (ids: number[], on: boolean) => {
    canvas.send(on ? 'favourite' : 'unfavourite', ids)
    if (!(await change('/favourite', { ids, on }))) canvas.send(on ? 'unfavourite' : 'favourite', ids)
    canvas.send('clear')
  }
  const hide = async (ids: number[], on: boolean) => {
    if (!(await change('/hide', { ids, on }))) return
    canvas.send('clear')
    tell(t(on ? 'archived' : 'unarchived'), () => void hide(ids, !on))
  }
  const drop = async (ids: number[]) => {
    if (album === null || !(await change(`/albums/${album}/without`, { ids }))) return
    canvas.send('clear')
    tell(t('album.dropped'))
  }
  const part = async (ids: number[]) => {
    if (someone === null || !(await change(`/people/${someone}/without`, { ids }))) return
    canvas.send('clear')
    tell(t('person.parted'))
  }
  return { star, hide, drop, part }
}

export function useActs(place: Place) {
  const { canvas, view, tell } = place
  const t = useT()
  const visit = useVisit()
  const call = useCall()
  const { star, hide, drop, part } = useMarks(place)
  const [picture, setPicture] = useState<Picture | null>(null)
  const [isOpened, setOpened] = useState(false)
  const [gathered, gather] = useState<number[]>([])

  const answer = async (type: 'range' | 'save', data: object) => {
    const { data: found } = await call('post', post(type === 'range' ? '/range' : '/named'), data)
    if (found) canvas.send(type, found)
    else tell(t('failed'))
  }
  const correct = async (sent: Json) => {
    const { id, version, isBack, file } = fieldsOf(sent)
    const { data, errors } = await call('post', post(`/photos/${Number(id)}/correct`), { version: String(version) }, { files: [String(file)] })
    if (!data || Object.keys(errors ?? {}).length > 0) {
      canvas.send('uncorrected')
      return tell(t('correct.failed'))
    }
    canvas.send('corrected', data)
    if (isBack === true) tell(t('correct.back'))
    else tell(t('correct.done'), () => canvas.send('back'))
  }
  const show = async ([id]: number[]) => {
    if (id === undefined || Number(picture?.id) === id) return setPicture(null)
    const { data } = await call('get', get(`/photos/${id}`))
    setPicture(pictureOf(data))
  }
  const follow = async ([id]: number[]) => {
    if (picture === null || id === undefined || Number(picture.id) === id) return
    setPicture(null)
    await show([id])
  }
  const acts: Readonly<Record<string, (data: Json) => void>> = {
    sight: (data) => void visit('post', post('/sight'), sightOf(data, place, view), { background: true }),
    range: (data) => void answer('range', spanOf(data, place)),
    download: (data) => void answer('save', { ids: idsOf(data) }),
    favourite: (data) => void star(idsOf(data), true),
    unfavourite: (data) => void star(idsOf(data), false),
    archive: (data) => void hide(idsOf(data), true),
    unarchive: (data) => void hide(idsOf(data), false),
    gather: (data) => gather(idsOf(data)),
    drop: (data) => void drop(idsOf(data)),
    part: (data) => void part(idsOf(data)),
    details: (data) => void show(idsOf(data)),
    seen: (data) => void follow(idsOf(data)),
    opened: () => setOpened(true),
    closed: () => setOpened(false),
    preview: (data) => {
      const { id, file } = fieldsOf(data)
      void visit('post', post(`/photos/${Number(id)}/preview`), {}, { background: true, files: [String(file)] })
    },
    correct: (data) => void correct(data),
    moving: () => tell(t('correct.moving')),
    failed: () => tell(t('failed')),
  }
  return { acts, picture, close: () => setPicture(null), isOpened, gathered, gather }
}
