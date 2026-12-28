import type { ComponentProps, Mark } from '@a-cloud/ui'
import type { choosing } from './cell-choices.ts'
import type { useText } from './model.ts'
import type { IssueRow } from './types.ts'

export type RowMark = NonNullable<ComponentProps<'ListItem'>['trailing']>[number]
export type Cells = ReturnType<typeof choosing>
export type Typing = { cells: Cells; onType: (issue: IssueRow, column: string, text: string) => void }

const hidden = (mark: Mark): RowMark => ({ ...mark, hideOnNarrow: true })

export function chosenIn(cells: Cells | undefined, issue: IssueRow, column: string, read: Mark[], hides = true): RowMark[] {
  const cell = cells?.cellOf(issue, column, read)
  if (!cell) return hides ? read.map(hidden) : read
  return [{ ...cell, ...('value' in cell ? { marks: read } : {}), key: column, ...(hides ? { hideOnNarrow: true } : {}) }]
}

export function editingOf(typing: Typing | undefined, issues: readonly IssueRow[], columns: readonly string[], t: ReturnType<typeof useText>): Pick<ComponentProps<'List'>, 'choices' | 'onEdit'> {
  if (!typing) return {}
  const { cells, onType } = typing
  return {
    choices: columns.map((key) => ({ key, title: t(`prj.col.${key}`), ...(cells.shared.get(key) ? { choices: cells.shared.get(key) } : {}) })),
    onEdit: ({ item, key, text }) => {
      const issue = issues.find(({ id }) => String(id) === item)
      if (issue) onType(issue, key, text)
    },
  }
}
