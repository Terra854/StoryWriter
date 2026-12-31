/** Contain render failures without displaying or recording the author's content. */
import { Component, type ReactNode } from 'react';

/**
 * The boundary wraps the renderer so a failed workspace can be unmounted cleanly.
 */
interface ErrorBoundaryProps {
  children: ReactNode;
}

/**
 * Keep only a flag. Error objects may contain paths, document text or credentials.
 */
interface ErrorBoundaryState {
  failed: boolean;
}

/** React's default reporting includes the thrown value and component stack. */
function reportRenderFailure() {
  console.error('StoryWriter renderer error SW-UI-001');
}

/** Leave recovery to the author. An automatic reload could discard unsaved work. */
export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  /** Override all three React root reporting paths, including errors outside a boundary. */
  static readonly rootHandlers = {
    onCaughtError: reportRenderFailure,
    onUncaughtError: reportRenderFailure,
    onRecoverableError: reportRenderFailure,
  };

  state: ErrorBoundaryState = { failed: false };

  static getDerivedStateFromError(): ErrorBoundaryState {
    return { failed: true };
  }

  render() {
    if (this.state.failed) {
      return (
        <main role="alert" style={{ padding: '2rem', maxWidth: '42rem' }}>
          <h1>StoryWriter couldn’t display the workspace</h1>
          <p>
            Restart StoryWriter and reopen your project. Check for recovered drafts before editing.
          </p>
          <p>Unsaved changes may be missing. Error code SW-UI-001.</p>
        </main>
      );
    }

    return this.props.children;
  }
}
