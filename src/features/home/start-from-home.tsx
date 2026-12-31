/**
 * Renders the Start from home interface for the home feature. Components here translate props
 * and store state into author-facing controls.
 */
import type { ComponentType } from 'react';

import { StoryWriterHome } from '../../app/StoryWriterUI';

import type {
  ModelProfile,
  ModelProfileDraft,
  ModelProfileTestResult,
} from '../ai/model-connection-profiles.types';
import type { StartFromHomeRecentProject } from './start-from-home.types';

/**
 * Describes the Start From Home Props shape used by the Start from home workflow.
 */
interface StartFromHomeProps {
  recentProjects: StartFromHomeRecentProject[];
  recentProjectsError?: boolean;
  onRetryRecentProjects?: () => void | Promise<void>;
  onOpenProject: () => void;
  onOpenRecentProject: (rootPath: string) => void;
  onRemoveRecentProject?: (rootPath: string) => void | Promise<void>;
  onNewStory: (story?: { name?: string }) => void;
  onOpenSettings?: () => void;
  modelProfiles?: ModelProfile[];
  activeModelProfileId?: string | null;
  modelProfileStatus?: string | null;
  modelProfileError?: string | null;
  modelProfileTestResult?: ModelProfileTestResult | null;
  onSaveModelProfile?: (draft: ModelProfileDraft) => void | Promise<void>;
  onSetActiveModelProfile?: (profileId: string) => void | Promise<void>;
  onDeleteModelProfile?: (profileId: string) => void | Promise<void>;
  onTestModelProfile?: (profileId: string) => void | Promise<void>;
  onRefreshModelProfiles?: () => void | Promise<void>;
  onClearModelProfileFeedback?: () => void;
}

/**
 * Renders or coordinates Start From Home View for the Start from home UI flow.
 */
export function StartFromHomeView(props: StartFromHomeProps) {
  const Home = StoryWriterHome as ComponentType<StartFromHomeProps>;
  return <Home {...props} />;
}
