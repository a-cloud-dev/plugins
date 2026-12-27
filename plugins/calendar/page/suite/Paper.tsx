import { Calendar, Print, type ComponentProps } from '@a-cloud/ui'

type Props = { title: string; onDone: () => void; shown: ComponentProps<'Calendar'> }

export function Paper({ title, onDone, shown }: Props) {
  return (
    <Print title={title} onClose={onDone}>
      <Calendar {...shown} />
    </Print>
  )
}
