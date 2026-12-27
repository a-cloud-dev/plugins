import { Button, Dialog, FileLink, FilePicker, Image, Row, Stack, Surface, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fileTitle, fill, size } from '../shared/format.ts'
import type { Attached, Peek } from '../shared/types.ts'
import type { TilesData } from '../../surface/list/types.ts'

type Props = { message: string; files: Attached[]; onNeed: (file: string) => void; wanted: string; onFound: () => void; teller: Teller }

const START = 128
const LOWEST = 80
const AT_ONCE = 40
const pictureOf = (file: Attached) => `${file.key}-picture`

function kindOf(file: Attached): string {
  const dot = file.name.lastIndexOf('.')
  const ending = dot < 0 ? '' : file.name.slice(dot + 1)
  return (ending || (file.media_type.split('/').at(-1) ?? '')).slice(0, 5).toUpperCase()
}

function Tiles({ files, onOpen }: { files: Attached[]; onOpen: (file: Attached | undefined) => void }) {
  const t = useT()
  const [height, setHeight] = useState(START)
  const data: TilesData = { tiles: files.map((file) => ({ key: file.picture ? pictureOf(file) : file.key, name: fileTitle(file.name) || t('file.unnamed'), size: size(t, file.size), kind: kindOf(file) })) }
  const pictures = files.filter((file) => file.picture && file.ready).map(pictureOf)
  const heard = (type: string, sent: unknown) => {
    if (type === 'height') return setHeight(Math.max(LOWEST, Number(sent)))
    onOpen(files.find((file) => file.key === sent || pictureOf(file) === sent))
  }
  return <Surface name="tiles" label={t('attachments')} data={data} files={Object.fromEntries(pictures.map((key) => [key, key]))} height={height} onMessage={({ type, data: sent }) => heard(type, sent)} />
}

export function Attachments({ message, files, onNeed, wanted, onFound, teller }: Props) {
  const t = useT()
  const [groups, setGroups] = useState(1)
  const [shown, setShown] = useState<Attached | null>(null)
  const [looked, setLooked] = useState<{ key: string; peek: Peek } | null>(null)
  const [keeping, setKeeping] = useState<Attached | null>(null)
  const nameOf = (file: Attached) => fileTitle(file.name) || t('file.unnamed')
  const keep = async (folder: number) => {
    if (keeping && (await teller.ask('post', post('/keep'), { message, index: keeping.index, folder: String(folder) })) !== null) teller.say(t('file.kept'))
    setKeeping(null)
  }
  const open = async (file: Attached | null) => {
    setShown(file)
    if (!file?.readable) return
    const peek = await teller.ask<Peek>('post', post('/peek'), { message, index: file.index })
    if (peek) setLooked({ key: file.key, peek })
  }
  const ready = files.some((file) => file.key === shown?.key && file.ready)
  useEffect(() => {
    if (shown && !ready && !shown.huge) onNeed(shown.key)
  }, [shown?.key, ready])
  const asked = files.find((file) => file.key === wanted)
  useEffect(() => {
    if (!asked) return
    onFound()
    void open(asked)
  }, [asked?.key])
  if (files.length === 0) return null
  const inside = shown && looked?.key === shown.key ? looked.peek : null
  const left = files.length - groups * AT_ONCE
  return (
    <>
      {Array.from({ length: groups }, (_, group) => (
        <Tiles key={group} files={files.slice(group * AT_ONCE, (group + 1) * AT_ONCE)} onOpen={(file) => void open(file ?? null)} />
      ))}
      {left > 0 ? <Button variant="text" onPress={() => setGroups(groups + 1)}>{fill(t('files.further'), { count: left })}</Button> : null}
      {shown ? (
        <Dialog title={nameOf(shown)} description={size(t, shown.size)} open onClose={() => setShown(null)}>
          <Stack gap={3}>
            {shown.picture ? <Image file={pictureOf(shown)} alt={nameOf(shown)} /> : null}
            {inside && inside.text === '' ? <Text tone="muted">{t('file.no_text')}</Text> : null}
            {inside && inside.text !== '' ? <TextField label={t('file.text')} value={inside.text} multiline disabled /> : null}
            {inside?.cut ? <Text tone="muted">{t('original.cut')}</Text> : null}
            {shown.huge ? <Text>{t('file.huge')}</Text> : ready ? null : <Text tone="muted">{t('files.loading')}</Text>}
            <Row gap={2}>
              {shown.huge ? <Button variant="outlined" to={get(`/original/${message}`)}>{t('original')}</Button> : <FileLink label={t('file.load')} file={shown.key} />}
              {shown.huge ? null : <Button variant="outlined" onPress={() => (setKeeping(shown), setShown(null))}>{t('file.keep')}</Button>}
            </Row>
          </Stack>
        </Dialog>
      ) : null}
      <FilePicker label={t('file.keep')} open={keeping !== null} kind="folder" write onChoose={({ id }) => void keep(id)} onClose={() => setKeeping(null)} />
    </>
  )
}
