import { Head } from '@inertiajs/react'
import { OfficePage, type OfficeEditorProps } from '@/features/office'

export default function Editor({ editor }: { editor: OfficeEditorProps }) {
  return (
    <>
      <Head title={editor.file.name} />
      <OfficePage editor={editor} />
    </>
  )
}

Editor.layout = (page: React.ReactNode) => page
