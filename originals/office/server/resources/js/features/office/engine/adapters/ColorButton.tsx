import { useState, type ReactElement } from 'react'
import { useT } from '@/i18n'
import { ColorPicker, Surface, ToolbarButton } from '@/ui/kit'

type Props = { label: string; icon: ReactElement; value: string | null; disabled: boolean; onPick: (color: string | null) => void }

export function ColorButton({ label, icon, value, disabled, onPick }: Props) {
  const t = useT()
  const [anchor, setAnchor] = useState<HTMLElement | null>(null)
  return (
    <>
      <ToolbarButton
        label={label}
        menu
        disabled={disabled}
        icon={
          <span className="relative flex">
            {icon}
            <span className="absolute inset-x-0.5 -bottom-0.5 h-1 rounded-sm border border-border" style={value ? { backgroundColor: value } : undefined} />
          </span>
        }
        onClick={(event) => setAnchor(event.currentTarget)}
      />
      <Surface open={anchor !== null} anchor={anchor} onClose={() => setAnchor(null)} label={label} restoreFocus={false}>
        <ColorPicker
          value={value}
          resetLabel={t('office.color.none')}
          documentLabel={t('office.color.document')}
          customLabel={t('office.color.custom')}
          addLabel={t('office.color.add')}
          onPick={(color) => {
            setAnchor(null)
            onPick(color)
          }}
        />
      </Surface>
    </>
  )
}
