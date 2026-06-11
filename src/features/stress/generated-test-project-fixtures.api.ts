/**
 * Wraps Tauri command calls for Generated test project fixtures. Keeping backend invocations
 * here makes payload changes visible and keeps React components free of command names.
 */
import { invokeCommand } from '../../shared/api/tauriClient';
import type {
  GeneratedTestProjectFixtureRequest,
  GeneratedTestProjectFixtureResult,
} from './generated-test-project-fixtures.types';

/**
 * Performs the generate Test Project Fixture operation used by the Generated test project
 * fixtures workflow.
 */
export function generateTestProjectFixture(
  request: GeneratedTestProjectFixtureRequest,
): Promise<GeneratedTestProjectFixtureResult> {
  return invokeCommand<GeneratedTestProjectFixtureResult>('generate_test_project_fixture', {
    request,
  });
}
