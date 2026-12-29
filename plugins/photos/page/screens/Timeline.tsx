import { AppHeader, Button, Empty, Page, Surface, Toast, useCall, useState, useSurface, useT, useVisit, type Json } from '@a-cloud/ui'
import { post, type Timeline as Props } from '../generated.ts'
import { idsOf, pictureOf, sightOf, spanOf, type Picture } from '../picture.ts'
import { en } from '../texts/en.ts'
import { Details } from './Details.tsx'
import { Side } from './Side.tsx'
import { State } from './State.tsx'

type Told = { key: number; message: string; undo?: () => void }

const NOTHING = { waiting: 0, odd: 0, looking: false }
const WORDS = Object.keys(en).filter((key) => key.startsWith('words.'))

function useTold() {
  const [told, setTold] = useState<Told | null>(null)
  const tell = (message: string, undo?: () => void) => setTold((before) => ({ key: (before?.key ?? 0) + 1, message, ...(undo ? { undo } : {}) }))
  return { told, tell }
}

export function Timeline({ lens = 'all', days = [], total = 0, start = 0, cells = [], whole = [], sources = [], work = NOTHING }: Partial<Props>) {
  const t = useT()
  const visit = useVisit()
  const call = useCall()
  const canvas = useSurface()
  const [picking, setPicking] = useState(false)
  const [picture, setPicture] = useState<Picture | null>(null)
  const [isOpened, setOpened] = useState(false)
  const { told, tell } = useTold()

  const change = async (path: '/favourite' | '/hide', ids: number[], on: boolean) => {
    const { errors } = await call('post', post(path), { ids, on })
    if (Object.keys(errors ?? {}).length > 0) {
      tell(t('failed'))
      return false
    }
    return true
  }
  const star = async (ids: number[], on: boolean) => {
    canvas.send(on ? 'favourite' : 'unfavourite', ids)
    if (!(await change('/favourite', ids, on))) canvas.send(on ? 'unfavourite' : 'favourite', ids)
    canvas.send('clear')
  }
  const hide = async (ids: number[], on: boolean) => {
    if (!(await change('/hide', ids, on))) return
    canvas.send('clear')
    tell(t(on ? 'archived' : 'unarchived'), () => void hide(ids, !on))
  }
  const span = async (data: Json) => {
    const { data: found } = await call('post', post('/range'), spanOf(data, lens))
    if (found) canvas.send('range', idsOf(found))
    else tell(t('failed'))
  }
  const save = async (ids: number[]) => {
    const { data: found } = await call('post', post('/named'), { ids })
    if (found) canvas.send('save', found)
    else tell(t('failed'))
  }
  const show = async ([id]: number[]) => {
    if (id === undefined || Number(picture?.id) === id) return setPicture(null)
    const { data } = await call('get', `/photos/${id}`)
    setPicture(pictureOf(data))
  }
  const acts: Readonly<Record<string, (data: Json) => void>> = {
    sight: (data) => void visit('post', post('/sight'), sightOf(data, lens), { background: true }),
    range: (data) => void span(data),
    download: (data) => void save(idsOf(data)),
    favourite: (data) => void star(idsOf(data), true),
    unfavourite: (data) => void star(idsOf(data), false),
    archive: (data) => void hide(idsOf(data), true),
    unarchive: (data) => void hide(idsOf(data), false),
    details: (data) => void show(idsOf(data)),
    opened: () => setOpened(true),
    closed: () => setOpened(false),
    failed: () => tell(t('failed')),
  }

  const isEmpty = Number(total) === 0
  const words = Object.fromEntries(WORDS.map((key) => [key.slice('words.'.length), t(key)]))
  const files = Object.fromEntries([...cells.map(({ id }) => String(id)), ...whole.map((id) => `whole.${id}`)].map((name) => [name, name]))
  const isNew = sources.length === 0
  return (
    <Page title={t(lens)} fill={!isEmpty}>
      <AppHeader title={t(lens)} actions={<State work={work} />} />
      <Side lens={lens} canAdd={!isOpened} sources={sources} picking={picking} onPick={setPicking} onRemoved={() => tell(t('folder.removed'))} />
      {isEmpty ? (
        <Empty icon="picture" title={t(isNew ? 'empty.title' : lens)} body={t(isNew ? 'empty.text' : `empty.${lens}`)}>
          {isNew ? <Button variant="filled" onPress={() => setPicking(true)}>{t('folder.add')}</Button> : null}
        </Empty>
      ) : (
        <Surface key={lens} name="timeline" label={t('timeline.label')} height="fill" autoFocus surface={canvas} files={files} data={{ lens, days: [...days], total, start, cells: cells.map((cell) => ({ ...cell })), whole: [...whole], words }} onMessage={({ type, data }) => acts[type]?.(data)} />
      )}
      {picture ? <Details picture={picture} onClose={() => setPicture(null)} /> : null}
      {told ? <Toast key={told.key} message={told.message} {...(told.undo ? { action: t('undo'), onAction: told.undo } : {})} /> : null}
    </Page>
  )
}
