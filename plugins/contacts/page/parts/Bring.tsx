import { Button, DropArea, FileField, FilePicker, Row, Section, useState, useT, useVisit } from '@a-cloud/ui'
import { reasonOf } from '../shared/act.ts'

const ENDINGS = '.vcf,.vcard,.csv'
const KINDS = ['text/vcard', 'text/x-vcard', 'text/directory', 'text/csv', 'text/plain']

type Upload = { id: string }

export function Bring({ problem }: { problem: string }) {
  const t = useT()
  const visit = useVisit()
  const [isPicking, setPicking] = useState(false)
  const [isReading, setReading] = useState(false)
  const [reason, setReason] = useState(problem)
  const bring = async (file: string, files: string[]) => {
    setReading(true)
    setReason('')
    const errors = await visit('post', '/import', { file }, { files })
    setReading(false)
    setReason(reasonOf(t, errors) ?? '')
  }
  const take = (uploads: readonly Upload[]) => {
    if (uploads.length > 0) void bring('', uploads.slice(0, 1).map((upload) => upload.id))
  }
  return (
    <Section title={t('import')} hint={t('import.hint')}>
      <FileField label={t(isReading ? 'import.reading' : 'import.device')} accept={ENDINGS} disabled={isReading} error={reason === '' ? undefined : reason} onChange={take} />
      <Row>
        <Button disabled={isReading} onPress={() => setPicking(true)}>
          {t('import.files')}
        </Button>
      </Row>
      <DropArea label={t('import.drop')} accept={ENDINGS} onDrop={take} />
      <FilePicker
        label={t('import.files')}
        kind="file"
        accept={KINDS}
        open={isPicking}
        onClose={() => setPicking(false)}
        onChoose={({ id }) => {
          setPicking(false)
          void bring(String(id), [])
        }}
      />
    </Section>
  )
}
