import { Button, Dialog, Menu, Row, Stack, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { WriteTo } from './WriteTo.tsx'
import type { Act } from '../shared/act.ts'
import { fill, many } from '../shared/format.ts'
import { NameDialog } from '../shared/NameDialog.tsx'
import { listPath, withQuery } from '../shared/paths.ts'

type Props = { name: string; count: number; act: Act }

export function LabelTools({ name, count: held, act }: Props) {
  const t = useT()
  const visit = useVisit()
  const [opened, open] = useState<'rename' | 'delete' | 'mail' | null>(null)
  const rename = async (wanted: string) => {
    if (await act.quiet('put', '/labels', { from: name, name: wanted })) await visit('get', listPath({ label: wanted }))
  }
  const remove = async (contacts: boolean) => {
    if (await act.quiet('delete', '/labels', { name, contacts })) await visit('get', '/')
  }
  const choose = (item: string) => {
    if (item === 'export') return void visit('get', withQuery('/exchange', { label: name }))
    if (item === 'print') return void visit('get', withQuery('/print', { label: name }))
    if (item === 'rename' || item === 'mail' || item === 'delete') open(item)
  }
  return (
    <>
      <Menu
        label={t('label.menu')}
        icon="tag"
        items={[
          { id: 'mail', label: t('mail.write'), icon: 'send' },
          { id: 'rename', label: t('label.rename'), icon: 'edit' },
          { id: 'export', label: t('export'), icon: 'download' },
          { id: 'print', label: t('print'), icon: 'print' },
          { id: 'delete', label: t('label.delete'), icon: 'trash', danger: true, separator: true },
        ]}
        onChoose={choose}
      />
      {opened === 'rename' ? <NameDialog title={t('label.rename')} label={t('label.name')} initial={name} busy={act.busy} onSave={(wanted) => void rename(wanted)} onClose={() => open(null)} /> : null}
      {opened === 'mail' ? <WriteTo path={withQuery('/addresses', { label: name })} act={act} onClose={() => open(null)} /> : null}
      <Dialog title={fill(t('label.delete.title'), { name })} open={opened === 'delete'} onClose={() => open(null)}>
        <Stack gap={3}>
          <Text>{t('label.delete.body')}</Text>
          <Row gap={2} align="end" wrap>
            <Button onPress={() => open(null)}>{t('cancel')}</Button>
            {held > 0 ? (
              <Button variant="danger" disabled={act.busy} onPress={() => void remove(true)}>
                {many(t, 'label.delete.both', held)}
              </Button>
            ) : null}
            <Button variant="filled" disabled={act.busy} onPress={() => void remove(false)}>
              {t('label.delete.only')}
            </Button>
          </Row>
        </Stack>
      </Dialog>
    </>
  )
}
