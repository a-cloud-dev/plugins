import { Dialog, Select, Stack, Text, useEffect, useState, useT } from '@a-cloud/ui'
import { useAsk, type Act } from '../shared/act.ts'

type Sections = { chosen: string | null; all: string[] }

const NONE = 'none'
const at = (section: string | null): string => (section === null ? NONE : `at:${section}`)

export function Excerpt({ page, act, onClose }: { page: number; act: Act; onClose: () => void }) {
  const t = useT()
  const { ask } = useAsk()
  const [found, setFound] = useState<Sections | null>(null)
  const [value, setValue] = useState(NONE)
  useEffect(() => {
    void ask<Sections | null>(`/pages/${page}/excerpt`, null).then((sections) => {
      setFound(sections)
      setValue(at(sections?.chosen ?? null))
    })
  }, [page])
  const save = async () => {
    const section = value === NONE ? null : value.slice(3)
    if (await act.run('put', `/pages/${page}/excerpt`, { section }, { done: t(section === null ? 'excerpt.off' : 'excerpt.on') })) onClose()
  }
  const lost = found?.chosen && !found.all.includes(found.chosen) ? [{ value: at(found.chosen), label: found.chosen }] : []
  const options = [
    { value: NONE, label: t('excerpt.none') },
    { value: at(''), label: t('excerpt.start') },
    ...lost,
    ...(found?.all ?? []).map((section) => ({ value: at(section), label: section })),
  ]
  return (
    <Dialog title={t('page.excerpt')} description={t('excerpt.hint')} open confirm={{ label: t('save'), disabled: act.busy || found === null || value === at(found.chosen) }} onConfirm={() => void save()} onClose={onClose}>
      <Stack gap={3}>
        <Select label={t('excerpt.section')} value={value} disabled={found === null} onChange={setValue} options={options} />
        {act.message === '' ? null : <Text tone="danger">{act.message}</Text>}
      </Stack>
    </Dialog>
  )
}
