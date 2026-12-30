import { Button, FilePicker, useState, useT } from '@a-cloud/ui'

export function Linking({ onAdd }: { onAdd: (node: string) => void }) {
  const t = useT()
  const [isPicking, setPicking] = useState(false)
  const choose = (id: string) => {
    setPicking(false)
    onAdd(id)
  }
  return (
    <>
      <Button onPress={() => setPicking(true)}>{t('write.fromFiles')}</Button>
      <FilePicker label={t('write.fromFiles')} kind="file" open={isPicking} onClose={() => setPicking(false)} onChoose={({ id }) => choose(String(id))} />
    </>
  )
}
