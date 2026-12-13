import { CUButton } from '@chronista-club/creo-ui/controls'
import { useEditorHost, useEditorMode } from '@chronista-club/creo-ui-editor-host'
import { CreoIcon } from '@chronista-club/creo-ui-icons-web'

/** Editor Mode toggle button; must be rendered inside `<EditorHostProvider>`. */
export default function EditorModeToggle() {
  const host = useEditorHost()
  const mode = useEditorMode()
  const on = () => mode() === 'on'
  return (
    <div class="cu-row cu-gap-s cu-center docs-preview-grid">
      <CUButton
        variant="ghost"
        size="s"
        pressed={on()}
        aria-label={`Editor Mode: ${on() ? 'ON' : 'OFF'}`}
        title={`Editor Mode ${on() ? 'ON' : 'OFF'} — click to toggle`}
        onClick={() => host.toggle()}
      >
        <CreoIcon name={on() ? 'ph:pencil-simple-fill' : 'ph:pencil-simple'} size={16} />
      </CUButton>
    </div>
  )
}
