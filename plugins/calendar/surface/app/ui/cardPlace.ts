type Point = { x: number; y: number }
const EDGE = 8
const ROOM_FOR_A_MESSAGE = 76

type Place = { at: Point; side: 'left' | 'right' | 'top' | 'bottom' }

export function cardPlace(at: Point, side: 'left' | 'right', isPhone: boolean, isTyped: boolean, height: number): Place {
  if (!isPhone) return { at: { x: at.x, y: at.y }, side }
  return isTyped ? { at: { x: EDGE, y: ROOM_FOR_A_MESSAGE }, side: 'bottom' } : { at: { x: EDGE, y: height }, side: 'top' }
}
