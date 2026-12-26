import { Button, Empty } from '@a-cloud/ui'
import type { IssueRequest } from './create-issue.tsx'
import { useText } from './model.ts'

export function FirstProject({ onCreating }: { onCreating: (request: IssueRequest) => void }) {
  const t = useText()
  return (
    <Empty icon="folder" title={t('prj.directory.empty')} body={t('prj.directory.emptyBody')}>
      <Button variant="filled" onPress={() => onCreating({})}>{t('prj.project.create')}</Button>
      <Button variant="outlined" onPress={() => onCreating({ examples: true })}>{t('prj.project.examples')}</Button>
    </Empty>
  )
}
