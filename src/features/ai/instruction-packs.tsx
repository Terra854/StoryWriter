/**
 * Renders the Instruction packs interface for the ai feature. Components here translate props
 * and store state into author-facing controls.
 */
import { BUILT_IN_INSTRUCTION_PACKS, instructionPackSummary } from './instruction-packs.store';
import type { InstructionTemplate } from './instruction-packs.types';

/**
 * Describes the Instruction Packs View Props shape used by the Instruction packs workflow.
 */
interface InstructionPacksViewProps {
  templates?: InstructionTemplate[];
}

/**
 * Renders or coordinates Instruction Packs View for the Instruction packs UI flow.
 */
export function InstructionPacksView({
  templates = BUILT_IN_INSTRUCTION_PACKS,
}: InstructionPacksViewProps) {
  return (
    <section className="ai-harness-card" aria-label="Instruction packs">
      <div>
        <h4>Instruction packs</h4>
        <p>{instructionPackSummary(templates)}</p>
      </div>
      <div className="ai-harness-chip-row">
        {templates.slice(0, 5).map((template) => (
          <span key={template.id}>{template.workflow}</span>
        ))}
      </div>
    </section>
  );
}
