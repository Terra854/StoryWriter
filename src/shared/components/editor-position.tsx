/** Give only the active workspace editor access to its saved position owner. */
import type { ReactNode } from 'react';
import { PositionContext, type Scope } from './editor-position-binding';

/** The editing surface is also used outside a project. Only this boundary enables persistence. */
export function EditorPositionScope({ workspace, tab, children }: Scope & { children: ReactNode }) {
  return <PositionContext.Provider value={{ workspace, tab }}>{children}</PositionContext.Provider>;
}
