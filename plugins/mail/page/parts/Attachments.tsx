import { Attachments as Files, Button, Dialog, FileLink, Image, Row, Stack, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import { boxed } from '../shared/paths.ts'
import type { Teller } from '../shared/act.ts'
import { MOST_FILES, fileTitle, fill, portions, size } from '../shared/format.ts'
import type { Attached, Peek } from '../shared/types.ts'
import { Keeping } from './Keeping.tsx'

type Props = { message: string; files: Attached[]; onNeed: (file: string) => void; wanted: string; onFound: () => void; teller: Teller }

const LONGEST_TYPE = 127
const pictureOf = (file: Attached) => `${file.key}-picture`

export function Attachments({ message, files, onNeed, wanted, onFound, teller }: Props) {
  const t = useT()
  const [groups, setGroups] = useState(1)
  const [shown, setShown] = useState<Attached | null>(null)
  const [looked, setLooked] = useState<{ key: string; peek: Peek } | null>(null)
  const [keeping, setKeeping] = useState<Attached[]>([])
  const nameOf = (file: Attached) => fileTitle(file.name) || t('file.unnamed')
  const drawn = (file: Attached) => ({
    id: file.key,
    name: nameOf(file),
    size: file.size,
    type: file.media_type.length > LONGEST_TYPE ? undefined : file.media_type,
    picture: file.picture && !file.huge ? pictureOf(file) : undefined,
    file: file.ready ? file.key : undefined,
  })
  const pressed = (file: Attached) => {
    if (!file.picture || file.huge) return void open(file)
    if (!file.ready) onNeed(file.key)
  }
  const found = (key: string, act: (file: Attached) => void) => {
    const file = files.find((one) => one.key === key)
    if (file) act(file)
  }
  const open = async (file: Attached) => {
    setShown(file)
    if (!file.readable) return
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
  const whole = files.filter((file) => !file.huge)
  const left = files.length - groups * MOST_FILES
  return (
    <>
      {portions(files, MOST_FILES).slice(0, groups).map((some) => (
        <Files key={some[0]?.key ?? ''} label={t('attachments')} files={some.map(drawn)} menu={[{ id: 'keep', label: t('file.keep'), icon: 'folder' }]} onOpen={(id) => found(id, pressed)} onChoose={({ file: id }) => found(id, (file) => setKeeping([file]))} />
      ))}
      {left > 0 ? <Button variant="text" onPress={() => setGroups(groups + 1)}>{fill(t('files.further'), { count: left })}</Button> : null}
      {whole.length > 1 ? <Row><Button variant="outlined" onPress={() => setKeeping(whole)}>{t('files.keep')}</Button></Row> : null}
      {shown ? (
        <Dialog title={nameOf(shown)} description={size(t, shown.size)} open onClose={() => setShown(null)}>
          <Stack gap={3}>
            {shown.picture && !shown.huge ? <Image file={pictureOf(shown)} alt={nameOf(shown)} /> : null}
            {inside && inside.text === '' ? <Text tone="muted">{t('file.no_text')}</Text> : null}
            {inside && inside.text !== '' ? <TextField label={t('file.text')} value={inside.text} multiline disabled /> : null}
            {inside?.cut ? <Text tone="muted">{t('original.cut')}</Text> : null}
            {shown.huge ? <Text>{t('file.huge')}</Text> : ready ? null : <Text tone="muted">{t('files.loading')}</Text>}
            <Row gap={2}>
              {shown.huge ? <Button variant="outlined" to={boxed(get(`/original/${message}`))}>{t('original')}</Button> : <FileLink label={t('file.load')} file={shown.key} />}
              {shown.huge ? null : <Button variant="outlined" onPress={() => (setKeeping([shown]), setShown(null))}>{t('file.keep')}</Button>}
            </Row>
          </Stack>
        </Dialog>
      ) : null}
      {keeping.length > 0 ? <Keeping key={keeping.map((file) => file.key).join()} message={message} files={keeping.map((file) => file.index)} teller={teller} onClose={() => setKeeping([])} /> : null}
    </>
  )
}
