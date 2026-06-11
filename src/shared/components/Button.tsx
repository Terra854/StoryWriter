/**
 * Renders the Button interface for the shared frontend feature. Components here translate
 * props and store state into author-facing controls.
 */
import type { ButtonHTMLAttributes, ReactNode } from 'react';

/**
 * Describes the Button Props shape used by the Button workflow.
 */
interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  icon?: ReactNode;
}

/**
 * Renders or coordinates Button for the Button UI flow.
 */
export function Button({ icon, children, type = 'button', ...props }: ButtonProps) {
  return (
    <button type={type} {...props}>
      {icon}
      {children}
    </button>
  );
}
