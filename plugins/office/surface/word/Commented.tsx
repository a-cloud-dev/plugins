import type { CSSProperties } from 'react'
import { useBegun } from '../ui/begun.ts'
import type { Model } from './model.ts'
import type { Box } from './session.ts'

type Props = { model: Model; styled: (box: Box) => CSSProperties | null | false | undefined }

export function Commented({ model, styled }: Props) {
  const held = useBegun<{ gone: boolean; marks: readonly Box[] }>(model.session, model.frame.remark, model.state.view.revision)
  return held?.marks.map((box, index) => {
    const style = styled(box)
    return style ? <i key={index} className="commented" style={style} /> : null
  })
}
