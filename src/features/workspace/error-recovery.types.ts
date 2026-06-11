/**
 * Defines TypeScript contracts for Error recovery. These shapes mirror backend responses,
 * project files, or shared UI state used by the workspace code.
 */
export interface RecoverableError {
  code: string;
  message: string;
  recovery: string[];
}

/**
 * Describes the Error Recovery Input shape used by the Error recovery workflow.
 */
export interface ErrorRecoveryInput {
  error: unknown;
  fallbackMessage: string;
  fallbackRecovery?: string[];
}
