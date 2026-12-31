/** Local guidance for assessing real keyboard, screen reader and display behavior. */
import { accessibilityGuidance } from './accessibility-basics.store';

/** Give the author a manual checklist without claiming any test has run. */
export function AccessibilityBasicsView() {
  return (
    <section className="accessibility-basics" aria-label="Accessibility basics">
      <p>
        Use these manual checks with your keyboard, screen reader or magnifier. This guide does not
        run an accessibility scan.
      </p>
      <ul>
        {accessibilityGuidance.map((item) => (
          <li key={item.workflow}>{item.label}</li>
        ))}
      </ul>
    </section>
  );
}
