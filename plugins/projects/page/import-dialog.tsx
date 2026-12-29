import { Checkbox, Dialog, FileField, Form, Stack, Text } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { ImportDates, ImportTypes } from './import-asked.tsx'
import { ImportColumns, isNamed, isReady, type Found } from './import-columns.tsx'
import { newRows, useImportFile } from './import-file.ts'
import { ImportNotes } from './import-notes.tsx'
import { ImportPeople } from './import-people.tsx'
import { ImportStages } from './import-stages.tsx'
import { usePlural, useText } from './model.ts'
import type { Person, Status } from './types.ts'

function ImportCount({ found }: { found: Found }) {
  const t = useText()
  const plural = usePlural()
  const fresh = newRows(found)
  if (!isNamed(found)) return null
  if (fresh === 0 && found.known > 0) return <Text>{t('prj.import.nothing')}</Text>
  return (
    <Stack gap={1}>
      <Text>{plural('prj.import.fresh', fresh)}</Text>
      {found.known > 0 ? <Text>{plural('prj.import.known', found.known)}</Text> : null}
    </Stack>
  )
}

type ImportDialogProps = { projectKey: string; people: Person[]; statuses: Status[]; mayAdd: boolean; onBegun: () => void; onClose: () => void }

export function ImportDialog({ projectKey, people, statuses, mayAdd, onBegun, onClose }: ImportDialogProps) {
  const t = useText()
  const file = useImportFile(projectKey, mayAdd)
  const { found, busy, adding } = file
  const submit = async () => {
    if (await file.begin()) onBegun()
  }
  return (
    <Dialog title={t('prj.import.title')} description={t('prj.import.hint')} open onClose={onClose}>
      <Form error={file.error} onSubmit={() => void submit()}>
        <FileField label={t('prj.import.file')} accept=".csv,.json,text/csv,application/json" onChange={file.choose} />
        {found ? (
          <Stack gap={4}>
            <ImportCount found={found} />
            <ImportColumns key={file.files[0]} found={found} disabled={busy} onChange={file.assign} />
            <ImportDates example={file.example} order={file.order} disabled={busy} onChange={file.arrange} />
            {mayAdd ? <Checkbox label={t('prj.import.statuses')} checked={adding} onChange={file.setAdding} /> : <Text tone="muted">{t('prj.import.member')}</Text>}
            <ImportStages stages={found.statuses} statuses={statuses} sent={file.sent} adding={adding} disabled={busy} onChange={file.setSent} />
            <ImportTypes types={file.types} disabled={busy} onChange={file.setTypes} />
            <ImportPeople strangers={found.strangers} people={people} given={file.given} disabled={busy} onChange={file.setGiven} />
            <ImportNotes title={t('prj.import.skipped')} notes={found.failed} />
            <ImportNotes title={t('prj.import.ahead')} notes={found.notes} />
          </Stack>
        ) : null}
        <Buttons label={t('prj.import.action')} disabled={busy || found === null || !isReady(found) || newRows(found) === 0} onClose={onClose} />
      </Form>
    </Dialog>
  )
}
