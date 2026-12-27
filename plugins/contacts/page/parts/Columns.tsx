import { Dialog, List, ListItem, Stack, Text, useT } from '@a-cloud/ui'
import { shownColumns } from './table.ts'

type Props = { chosen: string[]; onChange: (columns: string[]) => void; onClose: () => void }

export function moved(all: string[], items: string[], before: string | null): string[] {
  const rest = all.filter((key) => !items.includes(key))
  const at = before === null ? rest.length : rest.indexOf(before)
  return [...rest.slice(0, at), ...items, ...rest.slice(at)]
}

export function Columns({ chosen, onChange, onClose }: Props) {
  const t = useT()
  const shown = shownColumns(chosen)
  const others = chosen.filter((key) => !shown.includes(key))
  return (
    <Dialog title={t('columns.arrange')} open onClose={onClose}>
      <Stack gap={2}>
        <Text tone="muted">{t('columns.hint')}</Text>
        <List id="columns" label={t('columns.arrange')} onMove={({ items, before }) => onChange([...moved(shown, items, before), ...others])}>
          {shown.map((key) => (
            <ListItem key={key} id={key} title={t(`column.${key}`)} />
          ))}
        </List>
      </Stack>
    </Dialog>
  )
}
