export type Region = { left: number; top: number; width: number; height: number }
type Size = { width: number; height: number }

const AROUND = 1.5

export function cropOf(face: Region, picture: Size): { left: number; top: number; side: number } {
  const wish = Math.max(face.width * picture.width, face.height * picture.height) * AROUND
  const side = Math.min(wish, picture.width, picture.height)
  const inside = (middle: number, length: number) => Math.min(Math.max(0, middle - side / 2), length - side)
  return {
    left: inside((face.left + face.width / 2) * picture.width, picture.width),
    top: inside((face.top + face.height / 2) * picture.height, picture.height),
    side,
  }
}
