/**
 * Defines TypeScript contracts for Response recovery. These shapes mirror backend responses,
 * project files, or shared UI state used by the ai code.
 */
import type { StructuredResponseInterpretResult } from './structured-responses.types';

/**
 * Names the Response Recovery Result contract so related code can share one typed shape.
 */
export type ResponseRecoveryResult = StructuredResponseInterpretResult;
