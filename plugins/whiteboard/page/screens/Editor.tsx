import { FilePicker, Page, Surface, Toast, useCall, useEffect, useNarrow, useState, useSurface, useT, useVisit, type Json } from '@a-cloud/ui'
import { get, post, type Added, type Editor as Props } from '../generated.ts'
import { Remarks } from '../talk/Remarks.tsx'
import { spotOf, useTalk } from '../talk/talk.ts'
import { isThere, useAgain } from '../work/again.ts'
import { useOut } from '../work/out.ts'
import { Keys } from '../work/Keys.tsx'
import { useMeeting, VotingDialog } from '../work/Meeting.tsx'
import { Bar, type Told } from './Bar.tsx'

type Asked = { [key: string]: Json }

const askedOf = (data: Json): Asked => (typeof data === 'object' && data !== null && !Array.isArray(data) ? data : {})
const textsOf = (data: Json | undefined): string[] => (Array.isArray(data) ? data.filter((one) => typeof one === 'string') : [])

const toldOf = ({ undo, redo, writes, state, saved, losing }: Asked): Told => ({ undo: undo === true, redo: redo === true, writes: writes === true, state: String(state), saved: String(saved), losing: losing === true })

const PICTURES = ['image/*']

function useAdding({ file, added, surface }: { file: string; added: Added | null; surface: ReturnType<typeof useSurface> }) {
  const visit = useVisit()
  const [asked, setAsked] = useState<string | null>(null)
  const [wanted, setWanted] = useState<string | null>(null)
  const answer = (given: Asked | null) => {
    surface.send('answer', { id: asked, answer: given })
    setAsked(null)
    setWanted(null)
  }
  useEffect(() => void (wanted !== null && added?.file === wanted && answer({ key: `added ${added.file}`, name: added.name })), [wanted, added])
  const choose = async (id: string) => {
    setWanted(id)
    const errors = await visit('get', get(`/edit/${file}/with/${id}`))
    if (Object.keys(errors).length > 0) answer({ key: null })
  }
  return { ask: setAsked, isOpen: asked !== null && wanted === null, choose, leave: () => (answer(null), surface.focus()) }
}

function useAnswers({ file, version, surface }: { file: string; version: string; surface: ReturnType<typeof useSurface> }) {
  const call = useCall()
  const visit = useVisit()
  const [fresh, setFresh] = useState<string[]>([])
  const [turn, setTurn] = useState(0)
  const answer = (id: string, given: Asked | null) => surface.send('answer', { id, answer: given })
  useEffect(() => {
    if (fresh.length === 0) return
    fresh.forEach((id) => answer(id, { version }))
    setFresh([])
  }, [turn])
  const save = async (id: string, asked: Asked) => {
    const kept = typeof asked.kept === 'number' ? asked.kept : null
    const { data, errors } = await call('post', post(`/edit/${file}/save`), { version: String(asked.version), kept, pictures: textsOf(asked.pictures), missing: textsOf(asked.missing) }, { files: textsOf(asked.uploads) })
    answer(id, Object.keys(errors).length > 0 ? null : askedOf(data ?? null))
  }
  const keep = async (id: string, asked: Asked) => {
    const { errors } = await call('post', post(`/edit/${file}/pictures`), { key: String(asked.key) }, { files: textsOf(asked.uploads) })
    answer(id, Object.keys(errors).length > 0 ? null : { kept: true })
  }
  const renew = async (id: string) => {
    if (!(await isThere(call, file))) return answer(id, null)
    const errors = await visit('get', get(`/edit/${file}`))
    if (Object.keys(errors).length > 0) return answer(id, null)
    setFresh((held) => [...held, id])
    setTurn((held) => held + 1)
  }
  return (type: string, asked: Asked) => {
    const id = String(asked.id)
    if (type === 'save') void save(id, asked)
    if (type === 'picture') void keep(id, asked)
    if (type === 'fresh') void renew(id)
  }
}

export function Editor({ file = '', name = '', version = '', writable = false, person = '', me = '', pictures = [], added = null, remarks = [], older = false, thread = null, voting = null, clock = null, template = null }: Partial<Props>) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const isNarrow = useNarrow()
  const [told, setTold] = useState<Told | null>(null)
  const [turn, setTurn] = useState(0)
  const answers = useAnswers({ file, version, surface })
  const adding = useAdding({ file, added, surface })
  const talk = useTalk({ remarks, linked: thread, surface, isReady: told !== null })
  const meeting = useMeeting({ file, voting, clock, surface, isReady: told !== null, act: talk.act })
  const out = useOut({ file, name, act: talk.act })
  useEffect(() => void call('post', post(`/edit/${file}/seen`)), [file])
  const onTurn = () => {
    setTold(null)
    setTurn((held) => held + 1)
  }
  const again = useAgain({ file, surface, act: talk.act, isReady: told !== null && told.state !== 'stopped', onTurn })
  const hear = ({ type, data }: { type: string; data: Json }) => {
    if (type === 'state') return setTold(toldOf(askedOf(data)))
    if (type === 'stopped') setTold((held) => ({ undo: false, redo: false, writes: false, state: 'stopped', saved: 'saved', losing: held?.losing ?? false }))
    if (again.hear(type, data)) return
    if (type === 'laid') return void visit('get', get(`/edit/${file}`))
    if (type === 'pick') return adding.ask(String(askedOf(data).id))
    if (type === 'export') return out.take(askedOf(data))
    if (type === 'comment') return talk.begin(spotOf(askedOf(data)))
    if (type === 'thread') return talk.show(typeof data === 'number' ? data : null)
    if (!meeting.hear(type, askedOf(data), data)) answers(type, askedOf(data))
  }
  const go = (id: number) => {
    talk.show(id)
    surface.send('goto', id)
    if (isNarrow) talk.close()
  }
  const files: Record<string, string> = Object.fromEntries(['content', ...pictures.map((key) => `picture ${key}`)].map((key) => [key, key]))
  if (added) files[`added ${added.file}`] = 'added'
  return (
    <Page title={name} fill nav="none" unsaved={again.isCarrying || (told?.losing ?? false)}>
      <Bar file={file} name={name} told={told} surface={surface} talking={{ count: remarks.filter(({ parent, done }) => parent === null && !done).length, isOpen: talk.isOpen, toggle: talk.toggle }} onWork={meeting.work} onBack={() => void visit('get', get('/'))} />
      <Surface key={`${file}.${turn}`} name="whiteboard" height="fill" autoFocus label={`${name}, ${t('editor')}`} surface={surface} data={{ file, name, version, writable, person, me, pictures, template }} files={files} onMessage={hear} />
      {talk.isOpen ? <Remarks file={file} remarks={remarks} older={older} talk={talk} writes={writable} onGo={go} /> : null}
      <FilePicker key={`out ${out.asked}`} label={t('folder')} kind="folder" write="needed" open={out.isOpen} onClose={() => (out.leave(), surface.focus())} onChoose={({ id }) => void out.choose(String(id))} />
      {again.isAsking ? <FilePicker key={`copy ${again.asked}`} label={t('folder')} kind="folder" write="needed" open onClose={() => (again.leave(), surface.focus())} onChoose={({ id }) => again.choose(String(id))} /> : null}
      <Keys />
      <VotingDialog meeting={meeting} />
      {talk.act.message === '' ? null : <Toast message={talk.act.message} {...(talk.undo ? { action: t('undo'), onAction: talk.undo } : again.open ? { action: t('again.open'), onAction: again.open } : {})} />}
      <FilePicker label={t('add')} kind="file" accept={PICTURES} open={adding.isOpen} onClose={adding.leave} onChoose={({ id }) => void adding.choose(String(id))} />
    </Page>
  )
}
