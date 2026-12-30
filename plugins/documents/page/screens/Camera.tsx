import { AppHeader, Dialog, FilePicker, Page, Surface, Text, Toast, useEffect, useMemo, useState, useSurface, useT } from '@a-cloud/ui'
import type { Browsing } from './useShelf.ts'
import type { Uploads } from './useUploads.ts'

const WORDS = ['empty', 'empty.text', 'take', 'more', 'choose', 'done', 'page', 'cut', 'cut.text', 'cut.whole', 'cut.found', 'cut.done', 'corner.0', 'corner.1', 'corner.2', 'corner.3', 'turn', 'before', 'after', 'remove', 'working', 'saving', 'unread', 'full', 'failed'] as const

const isMade = (data: unknown): data is { id: string; name: string } => typeof data === 'object' && data !== null && 'id' in data && typeof data.id === 'string' && 'name' in data && typeof data.name === 'string'

export function Camera({ browsing, uploads }: { browsing: Browsing; uploads: Uploads }) {
  const t = useT()
  const surface = useSurface()
  const [count, setCount] = useState(0)
  const [isLeaving, setLeaving] = useState(false)
  const { message } = browsing.act
  const words = useMemo(() => ({ ...Object.fromEntries(WORDS.map((word) => [word, t(`camera.${word}`)])), cancel: t('cancel') }), [t])
  useEffect(() => surface.focus(), [])
  const leave = () => (count > 0 ? setLeaving(true) : uploads.stop())
  const hear = ({ type, data }: { type: string; data: unknown }) => {
    if (type === 'count') setCount(Number(data))
    if (type === 'leave') leave()
    if (type === 'made' && isMade(data)) uploads.take([{ id: data.id, name: data.name }])
  }
  return (
    <Page title={t('camera')} fill unsaved={count > 0}>
      <AppHeader title={t('camera')} back={t('all')} onBack={leave} />
      <Surface name="scan" label={t('camera')} surface={surface} height="fill" data={{ words }} onMessage={hear} />
      <FilePicker label={t('desk')} kind="folder" write="needed" open={uploads.isAsking} onClose={uploads.leave} onChoose={({ id, write }) => void uploads.choose(String(id), write !== false)} />
      <Dialog title={t('camera.leave')} open={isLeaving} onClose={() => setLeaving(false)} confirm={{ label: t('camera.leave.yes'), danger: true }} onConfirm={uploads.stop}>
        <Text>{t('camera.leave.text')}</Text>
      </Dialog>
      {message ? <Toast key={message} message={message} /> : null}
    </Page>
  )
}
