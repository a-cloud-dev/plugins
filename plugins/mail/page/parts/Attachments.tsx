import { Button, Dialog, FileLink, FilePicker, Image, Row, Stack, Surface, Text, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { size } from '../shared/format.ts'
import type { Attached } from '../shared/types.ts'
import type { TilesData } from '../../surface/list/types.ts'

type Props = { message: string; files: Attached[]; withFiles: boolean; teller: Teller }

const START = 128
const LOWEST = 80
const pictureOf = (file: Attached) => `${file.key}-picture`

function kindOf(file: Attached): string {
  const [ending = ''] = /[^.]+$/.exec(file.name.includes('.') ? file.name : '') ?? []
  return (ending || (file.media_type.split('/').at(-1) ?? '')).slice(0, 5).toUpperCase()
}

export function Attachments({ message, files, withFiles, teller }: Props) {
  const t = useT()
  const [height, setHeight] = useState(START)
  const [shown, setShown] = useState<Attached | null>(null)
  const [keeping, setKeeping] = useState<Attached | null>(null)
  if (files.length === 0) return null
  const nameOf = (file: Attached) => file.name || t('file.unnamed')
  const keep = async (folder: number) => {
    if (keeping && (await teller.ask('post', post('/keep'), { message, index: keeping.index, folder: String(folder) })) !== null) teller.say(t('file.kept'))
    setKeeping(null)
  }
  const data: TilesData = { tiles: files.map((file) => ({ key: file.picture ? pictureOf(file) : file.key, name: nameOf(file), size: size(t, file.size), kind: kindOf(file) })) }
  const pictures = withFiles ? files.filter((file) => file.picture).map(pictureOf) : []
  const heard = (type: string, sent: unknown) => {
    if (type === 'height') return setHeight(Math.max(LOWEST, Number(sent)))
    setShown(files.find((file) => file.key === sent || pictureOf(file) === sent) ?? null)
  }
  return (
    <>
      <Surface name="tiles" label={t('attachments')} data={data} files={Object.fromEntries(pictures.map((key) => [key, key]))} height={height} onMessage={({ type, data: sent }) => heard(type, sent)} />
      {shown ? (
        <Dialog title={nameOf(shown)} description={size(t, shown.size)} open onClose={() => setShown(null)}>
          <Stack gap={3}>
            {shown.picture ? <Image file={pictureOf(shown)} alt={nameOf(shown)} /> : null}
            {withFiles ? null : <Text tone="muted">{t('files.loading')}</Text>}
            <Row gap={2}>
              <FileLink label={t('file.load')} file={shown.key} />
              <Button
                variant="outlined"
                onPress={() => {
                  setKeeping(shown)
                  setShown(null)
                }}
              >
                {t('file.keep')}
              </Button>
            </Row>
          </Stack>
        </Dialog>
      ) : null}
      <FilePicker label={t('file.keep')} open={keeping !== null} kind="folder" write onChoose={({ id }) => void keep(id)} onClose={() => setKeeping(null)} />
    </>
  )
}
