import { RowCheck } from '@/ui/RowCheck'
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/ui/Table'
import { TableCard } from '@/ui/TableCard'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { useScope } from '../state/context'
import { Block } from './SettingsParts'

export function WorkflowMatrix() {
  const { t, project, config } = useScope()
  const rows = [{ id: null, name: t('prj.settings.anyStatus') }, ...config.statuses.map((status) => ({ id: status.id, name: status.name }))]
  const toggle = (from: number | null, to: number, name: string) => {
    const existing = config.transitions.find((transition) => transition.fromStatusId === from && transition.toStatusId === to)
    void act(() => projectsApi.configure(project.id, existing ? { action: 'removeTransition', id: existing.id } : { action: 'addTransition', name, fromStatusId: from, toStatusId: to }))
  }
  return (
    <Block title={t('prj.settings.transitions')} hint={t('prj.workflow.matrixHint')}>
      <TableCard>
        <Table aria-label={t('prj.settings.transitions')}>
          <TableHeader>
            <TableRow className="bg-sidebar hover:bg-sidebar">
              <TableHead>{t('prj.workflow.fromTo')}</TableHead>
              {config.statuses.map((status) => <TableHead key={status.id}>{status.name}</TableHead>)}
            </TableRow>
          </TableHeader>
          <TableBody>
            {rows.map((row) => (
              <TableRow key={row.id ?? 'any'}>
                <TableCell className="font-medium">{row.name}</TableCell>
                {config.statuses.map((status) => (
                  <TableCell key={status.id}>
                    {row.id === status.id ? null : (
                      <RowCheck checked={config.transitions.some((transition) => transition.fromStatusId === row.id && transition.toStatusId === status.id)} onChange={() => toggle(row.id, status.id, status.name)} label={t('prj.workflow.move', { from: row.name, to: status.name })} />
                    )}
                  </TableCell>
                ))}
              </TableRow>
            ))}
          </TableBody>
        </Table>
      </TableCard>
    </Block>
  )
}
