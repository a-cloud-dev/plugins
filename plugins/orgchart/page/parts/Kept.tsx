import { Button, Dialog, FileLink, FilePicker, Row, Text, Toast, useFormat, useT } from '@a-cloud/ui'
import type { Output } from '../shared/output.ts'
import type { InFiles } from '../shared/types.ts'

export function Kept({ output, kept }: { output: Output; kept: InFiles[] }) {
  const t = useT()
  const { fill } = useFormat()
  const file = kept.find(({ kind }) => kind === output.kept)
  const { asking } = output
  return (
    <>
      <FilePicker
        label={t('export.where')}
        kind="folder"
        write="needed"
        open={asking !== undefined}
        onClose={() => output.ask(undefined)}
        onChoose={({ id, write }) => {
          if (asking !== undefined && write) output.keep(asking, String(id))
          else output.failed('write')
        }}
      />
      <Dialog title={t('export.kept')} open={file !== undefined} onClose={output.close}>
        <Text>{fill('export.kept.is', { name: file?.name ?? '' })}</Text>
        <Row gap={2} wrap>
          {file ? <FileLink label={t('export.open')} node={Number(file.file)} name={file.name} variant="filled" /> : null}
          <Button onPress={() => output.ask(output.kept)}>{t('export.elsewhere')}</Button>
        </Row>
      </Dialog>
      {output.message === '' ? null : <Toast message={output.message} />}
    </>
  )
}
