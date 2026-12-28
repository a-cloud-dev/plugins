import { Attachments, DropArea, FileField, Stack } from '@a-cloud/ui'
import { useText } from './model.ts'

export type Dropped = { id: string; name: string; size: number }

type PicturesProps = { round: number; asked: boolean; dropped: Dropped[]; onPick: (picked: { id: string }[]) => void; onDropped: (dropped: Dropped[]) => void }

export function Pictures({ round, asked, dropped, onPick, onDropped }: PicturesProps) {
  const t = useText()
  return (
    <>
      <DropArea label={t('prj.issue.dropped')} onDrop={(files) => onDropped([...dropped, ...files.map(({ id, name, size }) => ({ id, name, size }))])} />
      {asked ? <FileField key={round} label={t('prj.issue.picture')} multiple onChange={onPick} /> : null}
      {dropped.length === 0 ? null : (
        <Stack>
          <Attachments as="rows" label={t('prj.attachments')} files={dropped} onRemove={(id) => onDropped(dropped.filter((file) => file.id !== id))} />
        </Stack>
      )}
    </>
  )
}
