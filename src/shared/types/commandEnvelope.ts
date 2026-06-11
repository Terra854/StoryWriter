/**
 * Defines shared TypeScript data contracts for Command Envelope. These contracts keep feature
 * stores, APIs, and components aligned.
 */
export interface CommandError {
  code: string;
  message: string;
  recovery?: string[];
}

/**
 * Describes the Command Success shape used by the Command Envelope workflow.
 */
export interface CommandSuccess<T> {
  ok: true;
  data: T;
  warnings: string[];
  trace_id: string;
}

/**
 * Describes the Command Failure shape used by the Command Envelope workflow.
 */
export interface CommandFailure {
  ok: false;
  error: CommandError;
  trace_id: string;
}

/**
 * Names the Command Envelope contract so related code can share one typed shape.
 */
export type CommandEnvelope<T> = CommandSuccess<T> | CommandFailure;

/**
 * Describes the Progress Event shape used by the Command Envelope workflow.
 */
export interface ProgressEvent {
  trace_id: string;
  phase: string;
  message: string;
  completed?: number;
  total?: number;
  cancelable: boolean;
}
