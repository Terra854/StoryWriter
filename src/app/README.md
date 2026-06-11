# App Boundary

The app boundary owns launch orchestration, route registration, global command registration, and shell-level state. It must preserve the accepted UI flow from `StoryWriterUI.tsx` while feature modules replace hardcoded data with typed state.
