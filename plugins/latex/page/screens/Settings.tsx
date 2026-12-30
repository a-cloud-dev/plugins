import { Dialog, Select, Stack, useState, useT } from '@a-cloud/ui'

type Props = { main: string; program: string; texts: string[]; onClose: () => void; onSave: (wanted: { main: string; program: string }) => void }

export function Settings({ main, program, texts, onClose, onSave }: Props) {
  const t = useT()
  const [wanted, setWanted] = useState({ main, program })
  const mains = texts.filter((path) => path.endsWith('.tex') || path === main).slice(0, 500)
  return (
    <Dialog title={t('settings')} open onClose={onClose} confirm={{ label: t('save') }} onConfirm={() => onSave(wanted)}>
      <Stack gap={3}>
        <Select label={t('settings.main')} value={wanted.main} options={mains.map((path) => ({ value: path, label: path }))} onChange={(main) => setWanted({ ...wanted, main })} />
        <Select label={t('settings.program')} value={wanted.program} options={['pdftex', 'xetex'].map((value) => ({ value, label: t(`program.${value}`) }))} onChange={(program) => setWanted({ ...wanted, program })} />
      </Stack>
    </Dialog>
  )
}
