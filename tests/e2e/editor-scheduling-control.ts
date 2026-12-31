/** An isolated CodeMirror control, bundled in memory only by the opt-in scheduling benchmark. */
import { defaultKeymap } from '@codemirror/commands';
import { EditorState } from '@codemirror/state';
import { EditorView, keymap } from '@codemirror/view';

// Read the same simulated desktop document as the shell. No React, persistence or application
// extensions run in this control. Serialize through CodeMirror so CRLF drift is detectable.
const bridge = (
  window as typeof window & {
    __TAURI_INTERNALS__: { invoke: (name: string) => Promise<{ content: string }> };
  }
).__TAURI_INTERNALS__;
void bridge.invoke('read_active_document').then(({ content }) => {
  const view = new EditorView({
    parent: document.body,
    doc: content,
    extensions: [
      EditorState.lineSeparator.of('\r\n'),
      EditorView.lineWrapping,
      keymap.of(defaultKeymap),
      EditorView.theme({
        '&': { height: '90vh', maxWidth: '760px' },
        '.cm-scroller': { overflow: 'auto' },
      }),
    ],
  });
  Object.assign(window, { readControl: () => view.state.sliceDoc() });
});
