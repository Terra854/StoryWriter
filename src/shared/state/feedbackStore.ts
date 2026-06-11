/**
 * Defines shared frontend state for Feedback Store. Centralizing this state prevents feature
 * views from duplicating cross-workspace coordination.
 */
import { create } from 'zustand';

import { createFeedbackToast } from 'src/features/workspace/toasts-and-feedback.store';
import type { ToastMessage } from 'src/shared/components/Toast';

/**
 * Describes the Feedback Store shape used by the Feedback Store workflow.
 */
interface FeedbackStore {
  toasts: ToastMessage[];
  pushToast: (toast: Omit<ToastMessage, 'id'>) => void;
  clearToast: (id: string) => void;
}

/**
 * Exposes the Zustand state and actions for the Feedback Store workflow.
 */
export const useFeedbackStore = create<FeedbackStore>((set) => ({
  toasts: [],
  pushToast: (toast) =>
    set((state) => ({
      toasts: [
        ...state.toasts,
        {
          id: createFeedbackToast({
            message: toast.message,
            tone: toast.tone,
          }).id,
          ...toast,
        },
      ],
    })),
  clearToast: (id) => set((state) => ({ toasts: state.toasts.filter((toast) => toast.id !== id) })),
}));
