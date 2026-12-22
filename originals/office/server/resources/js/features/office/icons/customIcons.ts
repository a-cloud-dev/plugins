function lines(pitch: number, count: number, thickness = 56): string {
  const top = -480 - ((count - 1) * pitch) / 2
  return Array.from({ length: count }, (_, index) => {
    const y = top + index * pitch
    return `M180 ${y}h600v${thickness}H180z`
  }).join('')
}

export const CUSTOM_LAYERS: Readonly<Record<string, readonly { d: string; opacity: number }[]>> = {
  header_row: [{ d: 'M180-700H780V-540H180Z', opacity: 0.4 }],
}

export const CUSTOM_ICONS = {
  spacing_1: lines(120, 5),
  spacing_115: lines(150, 4),
  spacing_15: lines(200, 4),
  spacing_2: lines(260, 3),
  header_row: 'M120-200V-760H840V-200ZM180-260H780V-700H180ZM180-540H780V-480H180Z',
} as const
