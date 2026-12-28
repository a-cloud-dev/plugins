import { Button, List, Row, Stack, Text, type ComponentProps } from '@a-cloud/ui'
import { issueAddress } from './address.ts'
import { ListItem } from './fitting.tsx'
import { assigneeMark, dateOf, stateMarks, typeMark, unusualPriority, useText } from './model.ts'
import { chosenIn, editingOf, type RowMark, type Typing } from './row-marks.ts'
import type { IssueRow, Names } from './types.ts'

type LinesProps = Pick<ComponentProps<'Table'>, 'page' | 'onPage' | 'empty'> & {
  label: string
  issues: IssueRow[]
  names: Names
  checked: readonly number[]
  onCheck?: ((ids: number[]) => void) | undefined
  onOpen?: ((key: string) => void) | undefined
  open?: string | undefined
  staying?: ReadonlySet<number> | undefined
  typing?: Typing | undefined
}

export function IssueLines({ label, issues, names, checked, onCheck, onOpen, open, staying, typing, page, onPage, empty }: LinesProps) {
  const t = useText()
  const here = new Set(issues.map((issue) => issue.id))
  const words = (issue: IssueRow) => {
    const status = names.statuses.find((entry) => entry.id === issue.statusId)
    return [staying?.has(issue.id) ? t('prj.list.stays') : '', issue.key, status?.name, issue.dueDate === null ? '' : dateOf(issue.dueDate, t)].filter(Boolean).join(' · ')
  }
  const signs = (issue: IssueRow): RowMark[] => [...stateMarks(issue, t), ...unusualPriority(issue.priority, t), ...chosenIn(typing?.cells, issue, 'assignee', [assigneeMark(issue, t('prj.unassigned'))], false)]
  const check = onCheck ? (ids: string[]) => onCheck([...checked.filter((id) => !here.has(id)), ...ids.map(Number)]) : undefined
  return (
    <Stack gap={3}>
      <List label={label} {...editingOf(typing, issues, ['assignee'], t)} {...(empty ? { empty } : {})} {...(check ? { id: 'issues', selectable: true, selected: checked.filter((id) => here.has(id)).map(String), onSelect: check } : {})}>
        {issues.map((issue) => (
          <ListItem
            key={issue.id}
            id={String(issue.id)}
            title={issue.summary}
            oneLine
            struck={issue.resolved}
            selected={issue.key === open}
            description={words(issue)}
            leading={[typeMark(names.types.find((type) => type.id === issue.typeId))]}
            trailing={signs(issue)}
            {...(onOpen ? { onPress: () => onOpen(issue.key) } : { to: issueAddress(issue.projectKey, issue.key) })}
          />
        ))}
      </List>
      {page && onPage ? (
        <Row gap={2}>
          <Button variant="outlined" disabled={page.from <= 1} onPress={() => onPage('previous')}>{t('prj.list.previous')}</Button>
          <Text tone="muted">{`${page.from}–${page.to} / ${page.total}`}</Text>
          <Button variant="outlined" disabled={page.to >= page.total} onPress={() => onPage('next')}>{t('prj.list.next')}</Button>
        </Row>
      ) : null}
    </Stack>
  )
}
