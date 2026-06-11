/**
 * Implements Tauri Client behavior for the shared frontend layer. The file keeps related
 * helpers and declarations together so the workflow has a clear owner.
 */
import { invoke } from '@tauri-apps/api/core';

import type { CommandEnvelope } from 'src/shared/types/commandEnvelope';

/**
 * Centralizes raw Tauri invocation so feature APIs can stay typed and easy to mock.
 */
export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  return invoke<T>(command, args);
}

/** Invokes a Tauri command that returns the shared command-envelope shape. */
export async function invokeEnvelope<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<CommandEnvelope<T>> {
  return invoke<CommandEnvelope<T>>(command, args);
}
