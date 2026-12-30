import type { Sheet } from './reader.ts'
import type { Drawing } from './sheets.ts'

export class Photo implements Drawing {
  private constructor(private picture: ImageBitmap) {}

  static async open(bytes: ArrayBuffer): Promise<Photo | null> {
    return createImageBitmap(new Blob([bytes])).then(
      (picture) => new Photo(picture),
      () => null,
    )
  }

  get sheets(): Sheet[] {
    return [{ width: this.picture.width, height: this.picture.height }]
  }

  draw(_: number, scale: number): Promise<ImageBitmap> {
    const { width, height } = this.picture
    const size = (side: number) => Math.max(1, Math.round(side * Math.min(1, scale)))
    return createImageBitmap(this.picture, { resizeWidth: size(width), resizeHeight: size(height), resizeQuality: 'high' })
  }

  close(): void {
    this.picture.close()
  }
}
