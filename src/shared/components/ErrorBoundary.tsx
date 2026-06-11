/**
 * Renders the Error Boundary interface for the shared frontend feature. Components here
 * translate props and store state into author-facing controls.
 */
import { Component, type ErrorInfo, type ReactNode } from 'react';

/**
 * Describes the Error Boundary Props shape used by the Error Boundary workflow.
 */
interface ErrorBoundaryProps {
  children: ReactNode;
}

/**
 * Describes the Error Boundary State shape used by the Error Boundary workflow.
 */
interface ErrorBoundaryState {
  error: Error | null;
}

/**
 * Encapsulates Error Boundary behavior for the Error Boundary workflow.
 */
export class ErrorBoundary extends Component<ErrorBoundaryProps, ErrorBoundaryState> {
  state: ErrorBoundaryState = { error: null };

  static getDerivedStateFromError(error: Error): ErrorBoundaryState {
    return { error };
  }

  componentDidCatch(error: Error, info: ErrorInfo) {
    console.error('StoryWriter render failure', error, info);
  }

  render() {
    if (this.state.error) {
      return <div role="alert">The workspace could not render. Try reopening the project.</div>;
    }

    return this.props.children;
  }
}
